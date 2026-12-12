"""scanner: a definition tree-sitter loses is recovered from the LIVE text (calc, 2026-10-10)."""

from pathlib import Path

from rustconv.scanner import scan_file


def test_a_header_split_across_a_decided_arm_is_recovered(tmp_path: Path):
    # calc's winmain.c: two headers for one body, the first under an arm that is false here.
    c = tmp_path / "winmain.c"
    c.write_text(
        "static int helper(void) { return 0; }\n"
        "#if defined(__GNUC__) && !defined(__REACTOS__)\n"
        "int WINAPI WinMain(HINSTANCE h, HINSTANCE p, LPSTR c, int n)\n"
        "#else\n"
        "int WINAPI _tWinMain(HINSTANCE h, HINSTANCE p, LPTSTR c, int n)\n"
        "#endif\n"
        "{\n    return helper();\n}\n"
    )
    names = {f.name for f in scan_file(c).functions}
    assert {"helper", "_tWinMain"} <= names and "WinMain" not in names


def test_a_statement_macro_without_its_semicolon_does_not_swallow_the_next_function(
    tmp_path: Path,
):
    # calc's theme.c: `GET_CB(x)` brings its own `;`, and Theme_Stop vanished after it.
    c = tmp_path / "theme.c"
    c.write_text(
        "#define GET_CB(n) p_##n = 0;\n"
        "void Theme_Start(void)\n{\n    GET_CB(OpenThemeData)\n    GET_CB(CloseThemeData)\n}\n\n"
        "void Theme_Stop(void)\n{\n    return;\n}\n"
    )
    names = {f.name for f in scan_file(c).functions}
    assert {"Theme_Start", "Theme_Stop"} <= names


def test_the_last_line_of_a_multiline_condition_gets_no_semicolon(tmp_path: Path):
    # aclui's checklist.c: `abs(ScrollDelta) >= WHEEL_DELTA)` closes a two-line `if (` and is
    # shaped like a statement macro, so the recovery pass made it `if (...);`.
    c = tmp_path / "wheel.c"
    c.write_text(
        "#define GET_CB(n) p_##n = 0;\n"
        "void Theme_Start(void)\n{\n    GET_CB(OpenThemeData)\n    GET_CB(CloseThemeData)\n}\n\n"
        "void Wheel(int lines, int delta)\n{\n"
        "    if (lines != 0 &&\n        abs(delta) >= WHEEL_DELTA)\n    {\n        scroll();\n    }\n}\n"
    )
    bodies = {f.name: f.body_text for f in scan_file(c).functions}
    assert "Wheel" in bodies
    assert "WHEEL_DELTA)\n" in bodies["Wheel"] and "WHEEL_DELTA);" not in bodies["Wheel"]


def test_a_phantom_from_an_arch_switched_prototype_does_not_veto_the_recovery(tmp_path: Path):
    # cdrom's shim: a prototype whose `__asm__` label differs per arch, both arms live. The
    # plain scan reports the NEXT body under the prototype's name; requiring that phantom in
    # the recovering scan kept the real definition out of the plan.
    c = tmp_path / "shim.c"
    c.write_text(
        "BOOLEAN\nAllocateIt(\n"
        "#if defined(_M_IX86)\n"
        '    PVOID Ext) __asm__("_Allocate@4");\n'
        "#else\n"
        '    PVOID Ext) __asm__("Allocate");\n'
        "#endif\n\n"
        "NTSTATUS\nMakeMdl(\n    PVOID Ext)\n{\n    return 0;\n}\n\n"
        "NTSTATUS\nUseIt(PVOID Ext)\n{\n    return AllocateIt(Ext) ? MakeMdl(Ext) : 1;\n}\n"
    )
    names = {f.name for f in scan_file(c).functions}
    assert {"MakeMdl", "UseIt"} <= names and "AllocateIt" not in names


def test_a_bare_x_macro_member_does_not_swallow_the_next_function(tmp_path: Path):
    # wine-11.23 wined3d_gl.h: `struct wined3d_gl_funcs` lists its members as bare
    # `ALL_WGL_FUNCS` X-macro lines. Tree-sitter's recovery from that ate the header's next
    # inlines, wined3d_gl_mag_filter/min_mip_filter, and `port macros` never saw them.
    h = tmp_path / "gl.h"
    h.write_text(
        "struct wined3d_gl_funcs\n{\n    struct\n    {\n        ALL_WGL_FUNCS\n    } wgl;\n"
        "    void (WINE_GLAPI *p_glEnableWINE)(GLenum cap);\n};\n\n"
        "static inline GLenum wined3d_gl_mag_filter(enum wined3d_texture_filter_type f)\n"
        "{\n    return magLookup[f];\n}\n"
    )
    assert "wined3d_gl_mag_filter" in {f.name for f in scan_file(h).functions}


def test_a_bare_x_macro_statement_stays_in_its_function_body(tmp_path: Path):
    # adapter_gl.c expands `ALL_GL_FUNCS` as STATEMENTS under a local USE_GL_FUNC: that line
    # is body text the translation needs, so only an aggregate's member list is blanked.
    c = tmp_path / "adapter.c"
    c.write_text(
        "static void load(struct gl_info *gl_info)\n{\n"
        "#define USE_GL_FUNC(f) gl_info->p_##f = 0;\n        ALL_GL_FUNCS\n#undef USE_GL_FUNC\n}\n"
    )
    fns = {f.name: f for f in scan_file(c).functions}
    assert "ALL_GL_FUNCS" in fns["load"].body_text


def test_an_x_macro_initializer_row_is_data_not_blanked(tmp_path: Path):
    # `static const struct x t[] = { ALL_ROWS };` -- its rows are the table's data.
    c = tmp_path / "tab.c"
    c.write_text(
        "static const struct row table[] =\n{\n    ALL_ROWS\n};\n\n"
        "static int f(void)\n{\n    return 0;\n}\n"
    )
    assert "ALL_ROWS" in scan_file(c).raw_source
