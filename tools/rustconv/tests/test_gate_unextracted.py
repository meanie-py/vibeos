"""The unextractable-body gate tells a C++ type member (owned elsewhere) from a lost function.

Two shapes it must keep apart, both from real translate logs:
- shellutils.h, translated for cabview/sendmail/mydocs/ntobjshex/fontext, drops four bodies:
  CComDebugObject (L268), CCoInitBase (L673/L683) and CDataObjectHIDA's conversion operator
  (L915). All are class code, owned by the class path or the CDataObjectHIDA local-RAII
  lowering, so the run proceeds and says so.
- winspool's printers.c dropped AddPrinterW (L377) and OpenPrinterW (L2685), both EXPORTS.
  The export guard missed them because `--target winspool` resolved to a module directory
  that does not exist, so there was no .spec to check against. That now refuses.
"""

from __future__ import annotations

import argparse
import types

import pytest

from rustconv import __main__ as m
from rustconv import scanner
from rustconv.config import REACTOS_ROOT

SHELLUTILS = REACTOS_ROOT / "sdk" / "include" / "reactos" / "shellutils.h"
PRINTERS = REACTOS_ROOT / "win32ss" / "printing" / "base" / "winspool" / "printers.c"


def _scan(path, unextracted, functions=()):
    return types.SimpleNamespace(
        path=path,
        raw_source=path.read_text(errors="replace") if path.is_file() else "",
        unextracted=list(unextracted),
        functions=list(functions),
    )


@pytest.mark.parametrize(
    ("line", "owner"),
    [(268, "CComDebugObject"), (673, "CCoInitBase"), (683, "CCoInitBase"), (915, "CDataObjectHIDA")],
)
def test_shellutils_drops_are_class_code(line, owner):
    assert m.enclosing_type_scope(SHELLUTILS.read_text(errors="replace"), line) == owner


@pytest.mark.parametrize("line", [377, 2685])
def test_winspool_drops_are_free_functions(line):
    assert m.enclosing_type_scope(PRINTERS.read_text(errors="replace"), line) is None


def test_scope_ignores_braces_in_comments_strings_and_directives():
    text = (
        "// struct Fake {\n"
        '#define OPEN "{"\n'
        "static const char *s = \"class X {\";\n"
        "extern \"C\" {\n"
        "int f(void)\n"
        "{\n"
        "    return 0;\n"
        "}\n"
        "}\n"
        "namespace n { struct S {\n"
        "  int g() { return 1; }\n"
        "}; }\n"
    )
    assert m.enclosing_type_scope(text, 5) is None  # in extern "C": still a free function
    assert m.enclosing_type_scope(text, 11) == "S"  # a member, through a namespace


def test_header_whose_drops_are_all_class_code_proceeds(capsys):
    lines = ("<unparsed> @ L268", "<unparsed> @ L673", "<unparsed> @ L683", "* operator @ L915")
    m._gate_unextracted(_scan(SHELLUTILS, lines), False, types.SimpleNamespace(spec_file=None))
    err = capsys.readouterr().err
    assert "4 of them are C++ type members" in err
    assert "CDataObjectHIDA (L915)" in err


def test_header_with_cpp_and_a_file_scope_drop_is_strict(tmp_path):
    h = tmp_path / "mixed.h"
    h.write_text(
        "struct T {\n  int m() { return 1; }\n};\n\nint free_fn(int x)\n{\n  return x;\n}\n"
    )
    scan = _scan(h, ["<unparsed> @ L2", "<unparsed> @ L5"])
    with pytest.raises(SystemExit):
        m._gate_unextracted(scan, False, types.SimpleNamespace(spec_file=None))
    m._gate_unextracted(scan, True, types.SimpleNamespace(spec_file=None))  # deliberate partial


def test_bare_target_name_without_a_module_dir_refuses():
    with pytest.raises(SystemExit, match="winspool:<dir"):
        m.resolve_target(argparse.Namespace(target="winspool"), PRINTERS)


def test_dir_form_target_lets_the_export_guard_see_the_spec():
    t = m.resolve_target(
        argparse.Namespace(target="winspool:win32ss/printing/base/winspool"), PRINTERS
    )
    s = scanner.scan_file(PRINTERS)
    s.functions = [f for f in s.functions if f.name not in ("AddPrinterW", "OpenPrinterW")]
    s.unextracted = ["<unparsed> @ L377", "<unparsed> @ L2685"]
    assert sorted(m._exports_lost_to_unextracted(s, t)) == ["AddPrinterW", "OpenPrinterW"]
