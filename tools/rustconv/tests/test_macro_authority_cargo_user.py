"""_derived_cargo_user_entry: a compile command for a .c of a fully cargo-linked Win32 module.

netcfgx compiles no C of its own (its one TU is a cargo-generated spec2def stub), so the call
seal and the c2rust anchor both refused to re-translate tcpipconf_notify.c with "no compile
command". The command is the user-mode base TU's compiler/target/global flags plus the module's
own derived include path and defines.
"""

import re
from pathlib import Path
from types import SimpleNamespace

import pytest

from rustconv import facts, macro_authority, profile_derive


def _module(tmp_path: Path, cargo: bool) -> Path:
    mod = tmp_path / "dll" / "win32" / "netcfgx"
    mod.mkdir(parents=True)
    (mod / "tcpipconf_notify.c").write_text("")
    (mod / "CMakeLists.txt").write_text(
        "add_cargo_module(netcfgx netcfgx-cargo netcfgx.dll\n    KIND win32dll)\n"
        if cargo
        else "add_library(netcfgx MODULE tcpipconf_notify.c)\n"
    )
    return mod


def _patch(monkeypatch, tmp_path: Path, mod: Path, unicode: bool | None = True) -> None:
    base = [
        "clang",
        "--target=x86_64-w64-mingw32",
        "-DWINVER=0x600",
        "-D_WIN32_WINNT=0x502",
        "-I",
        "/elsewhere/ufat/include",
        "-I/elsewhere/ufat",
        "-c",
        "-o",
        "ufat.o",
        str(tmp_path / macro_authority._USER_BASE_TU),
    ]
    monkeypatch.setattr(macro_authority, "_compile_entry", lambda *_a: list(base))
    derived = SimpleNamespace(
        module=SimpleNamespace(
            module_dir=mod,
            removed_definitions=["-D_WIN32_WINNT=0x502"],
            definitions=["-D_WIN32_WINNT=0x600"],
        ),
        env=SimpleNamespace(search=[(mod, "quote"), (tmp_path / "sdk" / "include", "system")]),
        # A cell's CMake parse never yields UNICODE: set_module_type is gone after the flip.
        ver_defs=[],
    )
    monkeypatch.setattr(profile_derive, "derive_source", lambda *_a, **_k: derived)
    monkeypatch.setattr(facts, "module_unicode", lambda _src: unicode)


def test_the_module_include_path_and_defines_replace_the_base_tus(tmp_path, monkeypatch):
    mod = _module(tmp_path, cargo=True)
    _patch(monkeypatch, tmp_path, mod)
    src = mod / "tcpipconf_notify.c"
    argv = macro_authority._derived_cargo_user_entry(tmp_path, "amd64", src)
    assert argv is not None
    assert argv[0] == "clang" and argv[-1] == str(src)
    assert "--target=x86_64-w64-mingw32" in argv and "-DWINVER=0x600" in argv
    # The base TU's own include path, outputs and source are gone; so is the define the
    # module's CMakeLists removes (remove_definitions), replaced by the module's own.
    assert not any("elsewhere" in a or a.endswith("ufat.c") for a in argv)
    assert "-c" not in argv and "-o" not in argv
    assert "-D_WIN32_WINNT=0x502" not in argv and "-D_WIN32_WINNT=0x600" in argv
    assert f"-I{mod}" in argv and "-DUNICODE" in argv and "-D_UNICODE" in argv


def test_a_module_that_still_compiles_c_through_cmake_gets_none(tmp_path, monkeypatch):
    mod = _module(tmp_path, cargo=False)
    _patch(monkeypatch, tmp_path, mod)
    assert (
        macro_authority._derived_cargo_user_entry(tmp_path, "amd64", mod / "tcpipconf_notify.c")
        is None
    )


def test_ntoskrnl_is_left_to_the_kernel_entry(tmp_path, monkeypatch):
    mod = _module(tmp_path, cargo=True)
    _patch(monkeypatch, tmp_path, mod)
    kfile = tmp_path / "ntoskrnl" / "ex" / "uuid.c"
    kfile.parent.mkdir(parents=True)
    kfile.write_text("")
    assert macro_authority._derived_cargo_user_entry(tmp_path, "amd64", kfile) is None


def test_unicode_comes_from_the_native_answer_not_the_cells_cmake(tmp_path, monkeypatch):
    """90 UNICODE cells were synthesized ANSI: their CMake has no set_module_type left."""
    mod = _module(tmp_path, cargo=True)
    src = mod / "tcpipconf_notify.c"
    _patch(monkeypatch, tmp_path, mod, unicode=False)
    argv = macro_authority._derived_cargo_user_entry(tmp_path, "amd64", src)
    assert argv is not None and "-DUNICODE" not in argv and "-D_UNICODE" not in argv
    _patch(monkeypatch, tmp_path, mod, unicode=None)
    with pytest.raises(macro_authority.MacroAuthorityError, match="UNICODE is unsettled"):
        macro_authority._derived_cargo_user_entry(tmp_path, "amd64", src)


def test_the_base_tu_is_still_compiled_as_c():
    """A flipped base TU has no compile command, and every cargo-linked module silently lost its
    own with it (ufat.c). Fix: name another plain user-mode .c in _USER_BASE_TU."""
    repo = Path(__file__).resolve().parents[3]
    tu = repo / macro_authority._USER_BASE_TU
    assert tu.is_file()
    cmake = "".join(p.read_text() for p in tu.parent.glob("*.cmake"))
    cmake += (tu.parent / "CMakeLists.txt").read_text()
    live = [line.split("#")[0] for line in cmake.splitlines()]
    assert any(re.search(rf"\b{re.escape(tu.name)}\b", line) for line in live)
