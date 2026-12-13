"""`port flip` on a cmake cell TEMPLATE (d3dx9.cmake's `add_d3dx9_target(NN)`)."""

from pathlib import Path

from rustconv import port

TEMPLATE = """function(add_x_target VERSION)
    set(_target x_${VERSION})
    set(_srcdir ${CMAKE_CURRENT_SOURCE_DIR}/../x_36)
    # ${_target}.dll is C, and cargo compiles and links it:
    add_library(${_target}_shims OBJECT ${_srcdir}/a.c ${_srcdir}/guid.c)
    add_cargo_module(${_target} ${_target}-cargo ${_target}.dll KIND win32dll DESTINATION d)
endfunction()
"""


def test_cell_template_is_detected_with_every_instance(tmp_path: Path) -> None:
    mod = tmp_path / "x_36"
    mod.mkdir()
    (mod / "x.cmake").write_text(TEMPLATE)
    for v in ("24", "36"):
        (tmp_path / f"x_{v}").mkdir(exist_ok=True)
        (tmp_path / f"x_{v}" / "CMakeLists.txt").write_text(f"add_x_target({v})\n")
    t = port._cell_template(mod)
    assert t is not None
    assert (t.func, t.prefix, t.target_var, t.src_var) == (
        "add_x_target",
        "x_",
        "_target",
        "_srcdir",
    )
    assert t.instances == ("24", "36")


def test_a_cell_function_the_module_does_not_call_is_not_its_template(tmp_path: Path) -> None:
    """d3dx10_43 carries d3dx10_forwarders.cmake for d3dx10_33..42 but is itself an
    ordinary cell; reading it as d3dx10_43's template made the flip refuse."""
    mod = tmp_path / "x_36"
    mod.mkdir()
    (mod / "x.cmake").write_text(TEMPLATE)
    (mod / "CMakeLists.txt").write_text("add_library(x_36_shims OBJECT a.c)\n")
    (tmp_path / "x_24").mkdir()
    (tmp_path / "x_24" / "CMakeLists.txt").write_text("add_x_target(24)\n")
    assert port._cell_template(mod) is None


def test_ordinary_module_has_no_template(tmp_path: Path) -> None:
    (tmp_path / "m").mkdir()
    (tmp_path / "m" / "CMakeLists.txt").write_text("add_library(m OBJECT a.c)\n")
    assert port._cell_template(tmp_path / "m") is None


def test_inline_sources_explode_inside_a_function_body() -> None:
    out = port._explode_inline_sources(TEMPLATE, "${_target}_shims")
    assert (
        "    add_library(${_target}_shims OBJECT\n"
        "        ${_srcdir}/a.c\n"
        "        ${_srcdir}/guid.c)"
    ) in out


def test_a_template_list_already_holding_the_stub_is_not_given_another() -> None:
    """A second `port flip` of d3dcompiler_43 added `${_srcdir}/rust_cohab_stub.c` again."""
    lines = [
        "    add_library(${_target}_shims OBJECT",
        "        # ${_srcdir}/a.c  # replaced by Rust (x.rs)",
        "        ${_srcdir}/rust_cohab_stub.c",
        "        ${_srcdir}/guid.c)",
    ]
    assert port._list_has_stub(lines, 1)
