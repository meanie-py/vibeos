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
    assert r["changed_to_pin"] == []
    # a Rust that lacks `b` is placed before it existed, and owes it
    r = wine_pin.file_baseline(
        "dlls/x/x.c", tags, {"a"}, _fetch({"wine-1.0": _V1, "wine-1.1": _V2, "wine-1.2": _V3}), _V3
    )
    assert r["tags"] == ["wine-1.0", "wine-1.0"]
    assert r["changed_to_pin"] == ["b"]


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
