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
