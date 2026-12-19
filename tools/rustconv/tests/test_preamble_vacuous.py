"""A preamble with nothing to translate is decided from the source, for $0."""

from rustconv.__main__ import _preamble_has_translatable_content as real


def test_header_switches_are_not_file_scope_content():
    # setuplib genlist.c: the model correctly answered nothing and the run hard-failed
    assert not real(
        '#include "precomp.h"\n#include "genlist.h"\n\n#define NDEBUG\n#include <debug.h>\n'
    )
    assert not real("#define WIN32_NO_STATUS\n#include <windef.h>\n#undef WIN32_NO_STATUS\n")


def test_real_content_still_goes_to_the_model():
    assert real("#define NDEBUG\nstatic const int table[] = { 1, 2 };\n")
    assert real("#define INITGUID\n#include <guiddef.h>\n")  # changes which GUIDs it emits
    assert real("#define MAX_ITEMS 10\n")  # a valued define is a constant


def test_a_locally_defined_switch_kills_its_ifndef_arm():
    from rustconv.dead_regions import never_compiled_lines

    # setuplib osdetect.c: `#define NDEBUG` up top, a debug dumper under `#ifndef NDEBUG`
    src = "#define NDEBUG\n#include <debug.h>\n#ifndef NDEBUG\nstatic void Dump(void) {}\n#endif\n"
    assert never_compiled_lines(src) == {4}
    # a define inside an arm we cannot decide decides nothing
    src = "#if DBG\n#define NDEBUG\n#endif\n#ifndef NDEBUG\nint x;\n#endif\n"
    assert never_compiled_lines(src) == set()
    # #undef cancels it
    src = "#define NDEBUG\n#undef NDEBUG\n#ifndef NDEBUG\nint x;\n#endif\n"
    assert never_compiled_lines(src) == set()


def test_a_tu_local_ifdef_switch_is_vacuous():
    from rustconv.__main__ import _preamble_has_translatable_content as has

    pre = "#define NDEBUG\n#define HIDE_FAT32_CHOICE\n"
    tu = pre + "void f(void) {\n#ifdef HIDE_FAT32_CHOICE\n  g();\n#endif\n}\n"
    assert not has(pre, tu)
    assert has(pre, tu + "int x = HIDE_FAT32_CHOICE;\n"), "a value read in code is content"
    assert has(pre), "without the TU text the switch is not provably vacuous"


def test_a_guarded_undef_is_vacuous():
    # tdihelpers tdi.c: the model answered in prose that there was nothing to translate
    pre = (
        "#include <afd.h>\n#ifdef UNIMPLEMENTED\n#undef UNIMPLEMENTED\n#endif\n"
        "#include <tdikrnl.h>\n#define NDEBUG\n#include <reactos/debug.h>\n"
    )
    assert not real(pre)
    assert real("#ifdef X\nstatic int y = 1;\n#endif\n"), "a conditional's body still counts"
    assert real("#undef X\n#define X 3\n")


def test_specifiers_split_off_a_function_definition_are_vacuous():
    # setupapi stubs.c: the scanner left `WINSETUPAPI BOOL` at file scope and the model said so
    tu = "WINSETUPAPI BOOL WINAPI SetupDiGetDeviceInterfaceAlias(IN HDEVINFO h)\n{\n}\n"
    assert not real("WINSETUPAPI BOOL", tu)
    assert real("WINSETUPAPI BOOL", "WINSETUPAPI BOOL Flag;\n"), "a variable is content"
    assert real("static int\nCounter = 0;\n", "static int Counter = 0;\n")
    assert real("WINSETUPAPI BOOL"), "without the TU text it is not provably a fragment"


def test_a_com_vtable_table_is_vacuous():
    # d3d11 decoder.c: the prompt says SKIP vtable tables, so the model answered nothing
    pre = (
        "WINE_DEFAULT_DEBUG_CHANNEL(d3d11);\n"
        "static const struct ID3D11VideoDecoderVtbl d3d11_video_decoder_vtbl =\n"
        "{\n    d3d11_video_decoder_QueryInterface,\n"
        "    /* IUnknown */ d3d11_video_decoder_AddRef,\n};\n"
    )
    assert not real(pre)
    assert real(pre + "static const int table[] = { 1, 2 };\n")
    # an exported (non-static) table, or one that is not a vtable, still goes to the model
    assert real("const struct IFooVtbl foo_vtbl = { a, b };\n")
    assert real("static const struct foo_ops ops = { a, b };\n")


def test_a_specifier_macro_that_only_heads_function_definitions_is_vacuous():
    # loadperf stubs.c: `#define LOADPERF_FUNCTION DWORD WINAPI`, used only as the head of
    # each stub's definition; the model said "no declarations to emit" in prose, twice
    tu = (
        "#define LOADPERF_FUNCTION DWORD WINAPI\n"
        "LOADPERF_FUNCTION\nBackupPerfRegistryToFileW(IN LPCWSTR a)\n{\n}\n"
        "LOADPERF_FUNCTION\nLoadMofFromInstalledServiceA(IN LPCSTR a)\n{\n}\n"
    )
    assert not real("#define LOADPERF_FUNCTION DWORD WINAPI\n", tu)
    # used anywhere else (a value, a cast), the macro is content
    assert real("#define X DWORD WINAPI\n", "X Foo(void);\nint y = X;\n")
    assert real("#define BUFSZ 256\n", "char b[BUFSZ];\n")
    assert real("#define LOADPERF_FUNCTION DWORD WINAPI\n"), "without the TU text it is content"
