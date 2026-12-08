"""A TU's local header that DEFINES external functions: the bodies a file-only translate loses.

windowscodecs' wincodecs_common.h defines 16 functions (decoder_*/encoder_* thunks,
copy_pixels, read_png_chunk, reverse_bgr8) and its one includer is wincodecs_common.c. The
scanner reads only the .c, so translate produced 6 functions and reported nothing; the flip
dropped the 16 and the DLL failed to link on every arch. The same shape is the CRT's
tcs*.h family (strcat.c IS tcscat.h). Per-TU copies (`static`, `inline`), prototypes,
macro bodies, SAL annotations and code under an `#if` must stay out of the fatal list.
"""

from __future__ import annotations

from pathlib import Path

import pytest

from rustconv import __main__ as m
from rustconv.scanner import scan_file

REPO = Path(__file__).resolve().parents[3]


def test_wincodecs_common_loses_all_sixteen():
    scan = scan_file(REPO / "dll/win32/windowscodecs/wincodecs_common.c")
    lost = {e.split(":")[1].split(" @")[0] for e in m.header_defined_functions(scan)}
    assert len(lost) == 16, lost
    assert {"decoder_initialize", "copy_pixels", "read_png_chunk", "reverse_bgr8"} <= lost
    assert "read_ulong_be" not in lost  # static inline: a per-TU copy


def test_gate_hard_fails_and_allow_partial_proceeds(capsys):
    scan = scan_file(REPO / "dll/win32/windowscodecs/wincodecs_common.c")
    with pytest.raises(SystemExit):
        m._gate_header_definitions(scan, allow_partial=False)
    m._gate_header_definitions(scan, allow_partial=True)
    assert "--allow-partial" in capsys.readouterr().err


def test_per_tu_copies_prototypes_macros_sal_and_conditionals_pass(tmp_path):
    (tmp_path / "x.h").write_text(
        "#ifndef X_H\n#define X_H\n"
        "static int helper(int a)\n{\n    return a;\n}\n"
        "extern void call_it(void *f);\n"
        "static inline void call_it(void *f)\n{\n}\n"
        "#define lock_init(l) lock_init_(l, __FILE__)\n"
        "static inline void lock_init_(void *l, const char *n)\n{\n}\n"
        "#ifdef DEBUGGING_PRINT\nchar *d2b(long d)\n{\n    return 0;\n}\n#endif\n"
        "int real_one(int a)\n{\n    return a + 1;\n}\n"
        "#endif\n"
    )
    (tmp_path / "x.c").write_text('#include "x.h"\nint own(void)\n{\n    return 0;\n}\n')
    cond: list[str] = []
    lost = m.header_defined_functions(scan_file(tmp_path / "x.c"), cond)
    assert [e.split(":")[1].split(" @")[0] for e in lost] == ["real_one"]
    assert [e.split(":")[1].split(" @")[0] for e in cond] == ["d2b"]


def test_a_tu_without_local_definitions_passes():
    scan = scan_file(REPO / "dll/win32/windowscodecs/main.c")
    assert m.header_defined_functions(scan) == []
