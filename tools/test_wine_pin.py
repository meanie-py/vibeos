"""Unit tests for tools/wine_pin.py's function scanner (what the drift counts rest on)."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import wine_pin

SRC = """\
struct read_buffer
{
    BYTE *data;
};

static HRESULT buffer_test_offset(const struct read_buffer *buffer, size_t offset)
{
    return S_OK;
}

DEFINE_THISCALL_WRAPPER(memory_allocator_Allocate, 8)
void* __thiscall memory_allocator_Allocate(void *this, ULONG size)
{
    return CoTaskMemAlloc(size);
}

static const struct vtbl table =
{
    f,
};
"""


def test_a_struct_parameter_does_not_hide_the_function():
    """ole32's stg_prop.c rewrite passes `const struct read_buffer *`: the scanner read those
    definitions as struct definitions, and the drift count lost them."""
    assert "buffer_test_offset" in wine_pin.functions(SRC)


def test_a_macro_line_above_a_definition_does_not_name_it():
    found = wine_pin.functions(SRC)
    assert "memory_allocator_Allocate" in found
    assert "DEFINE_THISCALL_WRAPPER" not in found


def test_struct_and_initializer_definitions_are_still_not_functions():
    found = wine_pin.functions(SRC)
    assert "read_buffer" not in found and "table" not in found and "vtbl" not in found


def test_a_comment_above_a_definition_does_not_name_it():
    """vartype.c's DECIMAL division was reported as `completed`, from its comment."""
    src = (
        "/* perform complete DECIMAL division in the internal representation. Returns\n"
        "   0 if the division was completed (even if quotient is set to 0) */\n"
        "static int VARIANT_DI_div(const VARIANT_DI *divisor)\n{\n    return 0;\n}\n"
    )
    assert list(wine_pin.functions(src)) == ["VARIANT_DI_div"]


# ---- baseline ------------------------------------------------------------------------------

_V1 = "static int a(void)\n{\n    return 1;\n}\n"
_V2 = _V1 + "static int b(void)\n{\n    return 2;\n}\n"
_V3 = _V2.replace("return 2;", "return 3;")
_V4 = _V1 + "static int c(void)\n{\n    DOUBLE d = 0;\n    return 0;\n}\n"


def _fetch(table):
    return lambda tag, path: table.get(tag)


def test_baseline_picks_the_tags_whose_names_match_the_rust():
    tags = ["wine-1.0", "wine-1.1", "wine-1.2"]
    r = wine_pin.file_baseline(
        "dlls/x/x.c",
        tags,
        {"a", "b"},
        _fetch({"wine-1.0": _V1, "wine-1.1": _V2, "wine-1.2": _V3}),
        _V3,
    )
    assert r["verdict"] == "MATCH"
    assert r["tags"] == ["wine-1.1", "wine-1.2"]
    # `b` changed at 1.2 without a name moving: the names cannot say the Rust has it, so
    # it is owed (measured from the OLDEST placed tag, never the newest)
    assert r["base"] == "wine-1.1"
    assert r["changed_to_pin"] == ["b"]
    # a Rust that lacks `b` is placed before it existed, and owes it
    r = wine_pin.file_baseline(
        "dlls/x/x.c", tags, {"a"}, _fetch({"wine-1.0": _V1, "wine-1.1": _V2, "wine-1.2": _V3}), _V3
    )
    assert r["tags"] == ["wine-1.0", "wine-1.0"]
    assert r["changed_to_pin"] == ["b"]


def test_baseline_measures_from_the_c_was_floor_inside_the_placed_range():
    """crypt32's cert.rs placed at wine-9.0..11.12 with our C at 10.0: measuring from 11.12
    dropped four functions changed in 10.13..11.10 from the worklist."""
    tags = ["wine-1.0", "wine-1.1", "wine-1.2", "wine-1.3"]
    v3 = _V3.replace("return 1;", "return 11;")  # `a` changes at 1.3, no name moves
    table = {"wine-1.0": _V1, "wine-1.1": _V2, "wine-1.2": _V3, "wine-1.3": v3}
    r = wine_pin.file_baseline("dlls/x/x.c", tags, {"a", "b"}, _fetch(table), v3, "wine-1.2")
    assert r["tags"] == ["wine-1.1", "wine-1.3"]
    assert r["base"] == "wine-1.2"
    assert r["changed_to_pin"] == ["a"]
    # a floor past the placed range: the newest placed tag (and measure() flags OLDER_THAN_C)
    r = wine_pin.file_baseline("dlls/x/x.c", tags, {"a"}, _fetch(table), v3, "wine-1.2")
    assert r["base"] == "wine-1.0"


def test_baseline_orders_tags_by_release_not_by_string():
    # "wine-1.10" sorts before "wine-1.8"/"wine-1.9" as a string; the range must not
    tags = ["wine-1.8", "wine-1.9", "wine-1.10"]
    table = {"wine-1.8": _V1, "wine-1.9": _V2, "wine-1.10": _V2}
    r = wine_pin.file_baseline("dlls/x/x.c", tags, {"a", "b"}, _fetch(table), _V2)
    assert r["tags"] == ["wine-1.9", "wine-1.10"]


def test_baseline_reports_functions_upstream_removed():
    tags = ["wine-1.0", "wine-1.1"]
    r = wine_pin.file_baseline(
        "dlls/x/x.c", tags, {"a", "b"}, _fetch({"wine-1.0": _V2, "wine-1.1": _V1}), _V1
    )
    assert r["tags"] == ["wine-1.0", "wine-1.0"]
    assert r["removed_in_pin"] == ["b"]


def test_a_function_moved_to_another_file_is_not_evidence_of_age():
    """rpcrt4: delegating_* moved cstub.c -> thunks.c at wine-9.8 and the Rust followed; the
    crate-wide names pinned cstub.rs to 9.0..9.7, a false OLDER_THAN_C."""
    tags = ["wine-1.0", "wine-1.1", "wine-1.2"]
    table = {"wine-1.0": _V2, "wine-1.1": _V1, "wine-1.2": _V1}  # `b` leaves x.c at 1.1
    other = {"wine-1.0": set(), "wine-1.1": {"b"}, "wine-1.2": {"b"}}  # ...into another file
    r = wine_pin.file_baseline("dlls/x/x.c", tags, {"a", "b"}, _fetch(table), _V1, None, other)
    assert r["verdict"] == "INDISTINGUISHABLE"
    # with `c` deciding it, the moved `b` still does not drag the placement back
    table = {"wine-1.0": _V2, "wine-1.1": _V1, "wine-1.2": _V4}
    r = wine_pin.file_baseline("dlls/x/x.c", tags, {"a", "b", "c"}, _fetch(table), _V4, None, other)
    assert r["tags"] == ["wine-1.2", "wine-1.2"]
    assert r["moved"] == ["b"] and r["removed_in_pin"] == []
    # without the other file's names, `b` is (wrongly) evidence: today's behaviour
    r = wine_pin.file_baseline("dlls/x/x.c", tags, {"a", "b", "c"}, _fetch(table), _V4)
    assert r["mismatches"] == 1


def test_indistinguishable_file_lists_last_changes_and_ignores_respellings():
    tags = ["wine-1.0", "wine-1.1", "wine-1.2"]
    v2 = _V2.replace("return 2;", "return 22;")
    v3 = v2.replace("return 1;", "return  1;")  # whitespace only
    r = wine_pin.file_baseline(
        "dlls/x/x.c",
        tags,
        {"a", "b"},
        _fetch({"wine-1.0": _V2, "wine-1.1": v2, "wine-1.2": v3}),
        v3,
    )
    assert r["verdict"] == "INDISTINGUISHABLE"
    assert r["last_changed"] == {"b": "wine-1.1"}


def test_semantic_ignores_wine_respellings_only():
    assert wine_pin._semantic("DOUBLE x; heap_free(p);") == wine_pin._semantic("double x; free(p);")
    assert wine_pin._semantic("x = 1;") != wine_pin._semantic("x = 2;")
    # _V4's DOUBLE is cosmetic, its new function is not
    assert "c" in wine_pin.functions(_V4)


def test_flipped_modules_finds_the_cells_body_crate(tmp_path):
    # dinput8's cargo cell builds dinput-rust; a module with no stub is still C; one whose
    # crate cannot be found is reported with None, not skipped.
    (tmp_path / "media/doc").mkdir(parents=True)
    (tmp_path / "media/doc/WINESYNC.txt").write_text(
        "dll/directx/wine/dinput8  # Synced to WineStaging-4.18\n"
        "dll/win32/sti             # Synced to Wine-10.0\n"
        "dll/win32/cstill          # Synced to Wine-10.0\n"
        "dll/directx/wine/wined3d  # Synced to wine-10.1-dev (b00c7619f1b). B\n"
    )
    for m in ("dll/directx/wine/dinput8", "dll/win32/sti", "dll/directx/wine/wined3d"):
        (tmp_path / m).mkdir(parents=True)
        (tmp_path / m / "rust_cohab_stub.c").write_text("")
    (tmp_path / "dll/win32/cstill").mkdir(parents=True)
    rust = tmp_path / "sdk/lib/rust"
    (rust / "dinput8-cargo").mkdir(parents=True)
    (rust / "dinput8-cargo/build.rs").write_text('.body("dinput-rust")\n')
    (rust / "dinput-rust/src").mkdir(parents=True)
    (rust / "sti-rust/src").mkdir(parents=True)
    got = {m.name: (v, c and c.parent.name) for m, v, c in wine_pin.flipped_modules(tmp_path)}
    assert got == {
        "dinput8": ("WineStaging-4.18", "dinput-rust"),
        "sti": ("Wine-10.0", "sti-rust"),
        "wined3d": ("wine-10.1-dev (b00c7619f1b). B", None),
    }


def test_c_was_tag_and_summarize():
    assert wine_pin.c_was_tag("wine-10.1-dev (b00c7619f1b)") == "wine-10.1"
    assert wine_pin.c_was_tag("WineStaging-4.18") == "wine-4.18"
    assert wine_pin.c_was_tag("our own fork") is None
    assert wine_pin.c_was_tag("WineStaging-4.0") == "wine-4.0"
    assert wine_pin.c_was_tag("wine-10.0") == "wine-10.0"
    rows = [
        {
            "verdict": "MATCH",
            "file": "dlls/x/a.c",
            "changed_to_pin": ["f", "g"],
            "removed_in_pin": ["h"],
            "older_than_c": True,
        },
        # only changes AFTER the C's tag are owed a check
        {
            "verdict": "INDISTINGUISHABLE",
            "file": "dlls/x/b.c",
            "last_changed": {"p": "wine-9.0", "q": "wine-10.5", "r": "wine-11.2"},
        },
    ]
    s = wine_pin.summarize(rows, "wine-10.0", "wine-9.0")
    assert s == {"files": 2, "changed": 2, "removed": 1, "to_check": 2, "older_than_c": ["a.c"]}


def test_merge3_keeps_both_sides_and_counts_conflicts():
    base = "a\nb\nc\nd\ne\n"
    ours = "a\n#ifdef __REACTOS__\nx\n#endif\nb\nc\nd\ne\n"
    wine = "a\nb\nc\nd\nE\n"
    text, n = wine_pin.merge3(ours, base, wine)
    assert n == 0 and "__REACTOS__" in text and text.endswith("E\n")
    text, n = wine_pin.merge3("a\nB1\nc\nd\ne\n", base, "a\nB2\nc\nd\ne\n")
    assert n == 1 and "<<<<<<< ours" in text and ">>>>>>> wine" in text


def test_winesync_line_covers_a_numbered_family_and_names_the_snapshot():
    text = (
        "dll/directx/wine/d3dx9_24 => 43 # Synced to wine-10.1-dev (b00c7619f1b)\n"
        "dll/win32/comdlg32            # Synced to Wine-10.0\n"
    )
    m = wine_pin._winesync_line("dll/directx/wine/d3dx9_36", text)
    assert m and m.group("path") == "dll/directx/wine/d3dx9_24"
    assert wine_pin._SNAPSHOT.search(m.group("ver")).group(1) == "b00c7619f1b"
    assert wine_pin._winesync_line("dll/directx/wine/d3dx9_44", text) is None
    assert wine_pin._winesync_line("dll/win32/comdlg32", text).group("ver") == "Wine-10.0"


def test_an_attribute_macro_before_the_name_is_not_the_name():
    src = (
        "static void PRINTF_ATTR(4, 5) declare_in_varying(int a,\n"
        "        const char *f, ...)\n{\n    a;\n}\n"
        "static void PRINTF_ATTR(4, 5) declare_out_varying(int a, const char *f, ...)\n"
        "{\n    b;\n}\n"
        "static HRESULT WINAPI plain(int x)\n{\n    c;\n}\n"
    )
    assert sorted(wine_pin.functions(src)) == ["declare_in_varying", "declare_out_varying", "plain"]


RESIDUE_BASE = """\
static void exec_nop(struct cs *cs, const void *data)
{
}

static void exec_transform(struct cs *cs, const void *data)
{
}

static void exec_draw(struct cs *cs, const void *data)
{
}
"""

RESIDUE_C = """\
static void exec_nop(struct cs *cs, const void *data)
{
}

static void exec_discard(struct cs *cs, const void *data)
{
}

static void exec_draw(struct cs *cs, const void *data)
{
}

static void (* const handlers[])(struct cs *cs, const void *data) =
{
    /* OP_NOP     */ exec_nop,
    /* OP_DISCARD */ exec_discard,
    /* OP_DRAW    */ exec_draw,
};
"""


def test_residue_names_a_dropped_function_and_a_table_out_of_order():
    """wine-11.23: wined3d dropped exec_transform-class functions the Rust kept, and inserted
    DISCARD at opcode 3 of an opcode-indexed table the 11.19 Rust still compiled without."""
    stale = (
        'unsafe extern "C" fn exec_nop() {}\nunsafe extern "C" fn exec_transform() {}\n'
        'unsafe extern "C" fn exec_discard() {}\nunsafe extern "C" fn exec_draw() {}\n'
        "static mut handlers: [Option<fn()>; 2] = [Some(exec_nop as fn()), Some(exec_draw)];\n"
    )
    out = wine_pin.residue({"cs.c": RESIDUE_BASE}, {"cs.c": RESIDUE_C}, {"cs.rs": stale})
    assert out["removed"] == ["exec_transform"]
    assert [(t["table"], t["missing"]) for t in out["tables"]] == [("handlers", ["exec_discard"])]
    fixed = stale.replace("exec_transform", "exec_kept_by_rust_only").replace(
        "[Some(exec_nop as fn()), Some(exec_draw)]",
        "[Some(exec_nop as fn()), Some(exec_discard), Some(exec_draw)]",
    )
    assert wine_pin.residue({"cs.c": RESIDUE_BASE}, {"cs.c": RESIDUE_C}, {"cs.rs": fixed}) == {
        "removed": [],
        "tables": [],
        "stale": [],
    }


def test_residue_table_order_ignores_literals_and_sizeof():
    """jscript's property names and oleaut32's `fmt[sizeof(HEADER)]` both read as functions."""
    c = (
        "static int stringify(void)\n{\n}\nstatic int JSON_stringify(void)\n{\n}\n"
        'static const prop_t props[] = { {L"stringify", JSON_stringify} };\n'
        "static const BYTE fmt[sizeof(HEADER)] =\n{\n  sizeof(HEADER), 0\n};\n"
    )
    rust = (
        "static props: [p; 1] = [p { n: S1, f: JSON_stringify }];\nstatic fmt: [u8; 2] = [2, 0];\n"
    )
    got = wine_pin.residue({"j.c": c}, {"j.c": c}, {"j.rs": rust})
    assert got == {"removed": [], "tables": [], "stale": []}


def test_residue_names_unchanged_c_whose_macro_moved_under_an_expanded_twin():
    """wine-11.23 dropped STATE_CLIPPLANE: STATE_BLEND moved by 8, the rows' text did not."""
    c = (
        "static const struct e rows[] = { {STATE_BLEND, blend}, {STATE_FIRST, first} };\n"
        "static int f(void)\n{\n    return STATE_BLEND;\n}\n"
    )
    old = "#define STATE_FIRST 1\n#define STATE_CLIP(a) (STATE_FIRST + 1 + (a))\n"
    old += "#define STATE_RAST (STATE_CLIP(8)) /* gone */\n#define STATE_BLEND (STATE_RAST + 1)\n"
    new = "#define STATE_FIRST  1\n#define STATE_RAST \\\n (STATE_FIRST + 1)\n"
    new += "#define STATE_BLEND (STATE_RAST + 1)\n"
    expanded = "static mut rows: [e; 2] = [e { s: 1 + 1 + 8 + 1 }, e { s: STATE_FIRST }];\n"
    expanded += 'unsafe fn f() -> i32 {\n    let _ = b"{";\n    STATE_BLEND\n}\n'
    assert wine_pin.moved_macros({"h": old}, {"h": new}) == {"STATE_RAST", "STATE_BLEND"}
    got = wine_pin.residue({"a.c": c, "a.h": old}, {"a.c": c, "a.h": new}, {"a.rs": expanded})
    assert got["stale"] == [
        {"file": "a.c", "kind": "table", "name": "rows", "macros": ["STATE_BLEND"]}
    ]
    named = expanded.replace("1 + 1 + 8 + 1", "STATE_BLEND as u32")
    assert not wine_pin.residue({"a.c": c, "a.h": old}, {"a.c": c, "a.h": new}, {"a.rs": named})[
        "stale"
    ]
    assert not wine_pin.residue({"a.c": c, "a.h": old}, {"a.c": c, "a.h": old}, {"a.rs": expanded})[
        "stale"
    ]


def test_c_tables_ignores_brackets_in_literals():
    # msxml3 at wine-11.23: xpath.c's parser tables hold '{' and "}" and crashed residue.
    text = (
        'static const char *const toks[] = { "{", "}}", "\\"{" };\n'
        "static const char open_[] = { '{', '\\'', '}' };\n"
        'static const WCHAR *const urls[] = { L"http://x/{" }; // a } comment\n'
    )
    got = wine_pin.c_tables(text)
    assert got["toks"] == '{ "{", "}}", "\\"{" }'
    assert got["open_"] == "{ '{', '\\'', '}' }"
    assert got["urls"] == '{ L"http://x/{" }'
