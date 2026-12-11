"""profile_derive inlines a CMake function() that defines targets (the 20 d3dx9 cells)."""

from rustconv import profile_derive as pd


def test_function_target_is_inlined_with_its_parameter(tmp_path):
    (tmp_path / "d3dx9.cmake").write_text(
        "function(add_d3dx9_target VERSION)\n"
        "    set(_target d3dx9_${VERSION})\n"
        "    add_library(${_target}_shims OBJECT a.c)\n"
        "    target_compile_definitions(d3dx9_${VERSION}_shims PRIVATE\n"
        "        D3DX_SDK_VERSION=${VERSION})\n"
        "endfunction()\n"
    )
    cm = tmp_path / "CMakeLists.txt"
    cm.write_text("include(d3dx9.cmake)\n\nadd_d3dx9_target(36)\n")
    assert pd._target_names(cm) == {"d3dx9_36_shims"}
    text = pd._inline_target_functions(pd._read_with_includes(cm))
    assert "D3DX_SDK_VERSION=36" in text and "${VERSION}" not in text


def test_a_non_literal_call_is_left_alone():
    text = "function(mk V)\n  add_library(t_${V} OBJECT a.c)\nendfunction()\nmk(${SOMETHING})\n"
    out = pd._inline_target_functions(text)
    assert "mk(${SOMETHING})" in out and "add_library(t_${SOMETHING}" not in out


def test_a_function_that_defines_no_target_is_untouched():
    text = "function(helper X)\n  message(${X})\nendfunction()\nhelper(1)\n"
    assert pd._inline_target_functions(text) == text
