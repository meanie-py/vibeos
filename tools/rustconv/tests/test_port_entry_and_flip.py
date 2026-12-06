"""`port integrate` respells tchar.h entry points; `port flip` finds a target's cmake file."""

from pathlib import Path

from rustconv.port import _tchar_entry_point


def _unit(tmp_path: Path, body: str) -> Path:
    p = tmp_path / "unit.rs"
    p.write_text(body)
    return p


def test_macro_spelling_becomes_the_unicode_name(tmp_path: Path) -> None:
    p = _unit(tmp_path, 'pub unsafe extern "system" fn _tWinMain() -> i32 { 0 }\n')
    assert _tchar_entry_point(p, unicode=True) == "_tWinMain -> wWinMain"
    assert "fn wWinMain(" in p.read_text()


def test_wrong_flavour_is_respelled_when_the_c_defines_the_macro(tmp_path: Path) -> None:
    # fdebug.c defines _tWinMain under UNICODE; the model wrote the ANSI expansion.
    p = _unit(tmp_path, 'pub unsafe extern "system" fn WinMain() -> i32 { 0 }\n')
    assert _tchar_entry_point(p, unicode=True, c_defines=frozenset({"_tWinMain"})) == (
        "WinMain -> wWinMain"
    )
    assert "fn wWinMain(" in p.read_text()


def test_a_c_that_defines_winmain_itself_is_left_alone(tmp_path: Path) -> None:
    p = _unit(tmp_path, 'pub unsafe extern "system" fn WinMain() -> i32 { 0 }\n')
    assert _tchar_entry_point(p, unicode=True) == ""
    assert "fn WinMain(" in p.read_text()


def test_flip_finds_a_target_defined_in_an_included_cmake(tmp_path: Path) -> None:
    from rustconv.port import _target_cmake_file

    (tmp_path / "CMakeLists.txt").write_text("include(misc/misc.cmake)\nadd_library(crt x.c)\n")
    (tmp_path / "misc").mkdir()
    (tmp_path / "misc" / "misc.cmake").write_text("add_library(getopt misc/getopt.c)\n")
    assert _target_cmake_file(tmp_path, "getopt") == tmp_path / "misc" / "misc.cmake"
    assert _target_cmake_file(tmp_path, "crt") == tmp_path / "CMakeLists.txt"
    # no definition anywhere: CMakeLists.txt, whose flip refusal then names the TU
    assert _target_cmake_file(tmp_path, "nope") == tmp_path / "CMakeLists.txt"
