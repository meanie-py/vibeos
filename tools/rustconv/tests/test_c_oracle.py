"""c_oracle: a flipped module's pre-flip C as an opt-in `<target>_c`, for runtime diffs."""

import re

import pytest

from rustconv import c_oracle as co

_CML = """\
include_directories(${REACTOS_SOURCE_DIR}/sdk/include/reactos/libs/fmifs)

list(APPEND SOURCE
    # active.c  # replaced by Rust (sdk/lib/rust/x-rust/src/x/active.rs)
    # help.c  # replaced by Rust (sdk/lib/rust/x-rust/src/x/help.rs)
    rust_cohab_stub.c
    x.h)

rust_staticlib_variant(x_rust x-rust "" TRUE)
add_executable(x ${SOURCE} x.rc)
add_dependencies(x rust_x_rust)
target_link_libraries(x ${x_rust_LIB})
add_pch(x x.h SOURCE)
if(CMAKE_C_COMPILER_ID STREQUAL "Clang")
    target_compile_options(x PRIVATE "-Wno-foo")
endif()
if(ARCH STREQUAL "i386")
    add_cd_file(TARGET x DESTINATION reactos/system32 FOR all)
endif()
set_module_type(x win32cui UNICODE)
target_link_libraries(x conutils ${PSEH_LIB})
add_importlibs(x msvcrt kernel32 ntdll)
set_wine_module_FIXME(x)
add_library(x_static STATIC helper.c)
add_executable(user EXCLUDE_FROM_ALL user.c)
target_link_libraries(user x)
add_cd_file(TARGET x DESTINATION reactos/system32 FOR all)
"""


def test_the_oracle_is_the_pre_flip_c_with_the_rust_dropped():
    out = co.generate(_CML)
    # The comment's own `)` must not end the source list early.
    assert "set(SOURCE_C_ORACLE\n    active.c\n    help.c\n    x.h\n)" in out
    assert "add_executable(x_c EXCLUDE_FROM_ALL ${SOURCE_C_ORACLE} x.rc)" in out
    assert "set_module_type(x_c win32cui UNICODE)" in out
    assert "target_link_libraries(x_c conutils ${PSEH_LIB})" in out
    assert "add_importlibs(x_c msvcrt kernel32 ntdll)" in out
    # A command naming the target alone configures it (Wine's defines, ARRAY_SIZE).
    assert "set_wine_module_fixme(x_c)" in out  # CMake names are case-insensitive
    for gone in ("rust", "add_pch", "add_cd_file", "rust_cohab_stub.c"):
        assert gone not in out.split("never shipped.")[1]
    # A conditional that configured the target keeps its condition; one left empty goes.
    assert 'if(CMAKE_C_COMPILER_ID STREQUAL "Clang")\ntarget_compile_options(x_c' in out
    assert "ARCH" not in out
    # A target that links the flipped one gets a C twin too, and keeps its own flag once.
    assert "add_executable(user_c EXCLUDE_FROM_ALL user.c)" in out
    assert "target_link_libraries(user_c x_c)" in out
    # Unrelated targets are not cloned.
    assert "x_static" not in out


def test_another_crates_rust_the_c_linked_is_kept():
    # rshell: CMenuBand was Rust (menuband-rust) before rshell's own TUs flipped.
    cml = (
        "list(APPEND SOURCE\n    # misc.cpp  # replaced by Rust (sdk/lib/rust/rshell-rust/src/rshell/misc.rs)\n"
        "    rust_cohab_stub.cpp)\n"
        "add_library(rshell MODULE ${SOURCE})\n"
        "add_dependencies(rshell rust_rshell_rust)\n"
        "target_link_libraries(rshell shellbars ${rshell_rust_LIB} ${MENUBAND_RUST_LIB})\n"
        "add_dependencies(rshell rust_menuband)\n"
    )
    out = co.generate(cml).split("never shipped.")[1]
    assert "target_link_libraries(rshell_c shellbars ${MENUBAND_RUST_LIB})" in out
    assert "add_dependencies(rshell_c rust_menuband)" in out
    assert "rshell_rust" not in out and "rust_cohab_stub" not in out


def test_an_unflipped_module_has_no_oracle():
    with pytest.raises(co.OracleError, match="nothing flipped"):
        co.generate("add_executable(x x.c)\n")


def test_write_includes_once_and_check_sees_staleness(tmp_path):
    (tmp_path / "CMakeLists.txt").write_text(_CML)
    assert co.write(tmp_path) is False
    assert co.write(tmp_path) is True  # current now
    assert (tmp_path / "CMakeLists.txt").read_text().count("include(c_oracle.cmake)") == 1
    (tmp_path / "CMakeLists.txt").write_text(
        (tmp_path / "CMakeLists.txt").read_text().replace("conutils", "conutils2")
    )
    assert co.write(tmp_path, check=True) is False


def test_an_inline_flipped_executable_gets_its_oracle():
    # `port flip` writes a single-list module's TUs inside add_executable (find, and every
    # batch C/D1 tool); only list(APPEND ..) was understood, so none could be oracled.
    cml = (
        'rust_staticlib_variant(find_rust find-rust "" TRUE)\n'
        "add_executable(find\n"
        "    # find.c  # replaced by Rust (sdk/lib/rust/find-rust/src/find/find.rs)\n"
        "    rust_cohab_stub.c\n"
        "    find.rc)\n"
        "add_dependencies(find rust_find_rust)\n"
        "target_link_libraries(find ${find_rust_LIB})\n"
        "set_module_type(find win32cui UNICODE)\n"
        "add_importlibs(find msvcrt kernel32)\n"
    )
    out = co.generate(cml)
    assert "add_executable(find_c EXCLUDE_FROM_ALL find.c find.rc)" in out
    assert "rust" not in out.split("never shipped.")[1].lower()


def test_the_varargs_shim_stays_out_of_the_oracle():
    # netsh: the flip's rust_varargs_shim.c defines PrintError etc. as trampolines into the
    # Rust; in the C oracle they collide with netsh.c's own definitions.
    cml = (
        "list(APPEND SOURCE\n"
        "    # netsh.c  # replaced by Rust (x)\n"
        "    rust_varargs_shim.c\n"
        "    rust_cohab_stub.c)\n"
        "add_executable(netsh ${SOURCE})\n"
    )
    assert "rust_" not in co.generate(cml)


def test_an_oracle_output_name_is_suffixed_too():
    # cmd_help's OUTPUT_NAME "help": the copied property made two rules for help.exe.
    cml = (
        "add_executable(cmd_help\n    # help.c  # replaced by Rust (x)\n    rust_cohab_stub.c)\n"
        'set_target_properties(cmd_help PROPERTIES OUTPUT_NAME "help")\n'
    )
    assert 'set_target_properties(cmd_help_c PROPERTIES OUTPUT_NAME "help_c")' in co.generate(cml)


def test_a_win32_executable_keeps_its_keyword_ahead_of_the_sources():
    from rustconv.c_oracle import generate

    cml = (
        "add_executable(testgui WIN32\n"
        "    # testgui.c  # replaced by Rust (sdk/lib/rust/testgui-rust/src/testgui/testgui.rs)\n"
        "    rust_cohab_stub.c\n    )\n"
        "set_module_type(testgui win32gui UNICODE)\n"
    )
    out = generate(cml)
    assert "add_executable(testgui_c WIN32 EXCLUDE_FROM_ALL testgui.c)" in out, out


def _git(repo, *args):
    import subprocess

    subprocess.run(
        ["git", "-c", "user.name=t", "-c", "user.email=t@t", *args],
        cwd=repo,
        check=True,
        capture_output=True,
    )


_PLAIN_C = """\
list(APPEND SOURCE
    a.c
    b.c
    precomp.h)

add_executable(cs ${SOURCE} rsrc.rc)
target_link_libraries(cs uuid wine)
set_module_type(cs win32cui UNICODE)
add_importlibs(cs ole32 msvcrt kernel32 ntdll)
add_cd_file(TARGET cs DESTINATION reactos/system32 FOR all)
"""

_CARGO = """\
# The translated C, kept on disk:
# a.c  # replaced by Rust (sdk/lib/rust/cs-rust/src/a.rs)
# b.c  # replaced by Rust (sdk/lib/rust/cs-rust/src/b.rs)
add_library(cs_res OBJECT rsrc.rc)
add_cargo_module(cs cs-cargo cs.exe
    KIND win32exe
    BODY_CRATE cs-rust)
"""


def _cell(root, name: str, imports: list[str]) -> None:
    """The cargo cell's build.rs, which owns a cargo module's import list."""
    d = root / "sdk/lib/rust" / f"{name}-cargo"
    d.mkdir(parents=True)
    (d / "build.rs").write_text(
        "".join(f'.import_lib("x/{i}.spec", "{i}.dll", "{i}")\n' for i in imports)
    )


def test_a_cargo_module_is_oracled_from_its_pre_cargo_text(tmp_path):
    """cscript: flipped AND moved to cargo in one commit. The cargo text says nothing about
    how cmake built it; the text before that commit is the C build, minus the flip."""
    _git(tmp_path, "init", "-q")
    cml = tmp_path / "CMakeLists.txt"
    cml.write_text(_PLAIN_C)
    for name in ("a.c", "b.c", "rsrc.rc"):  # on disk, as a real module's are (drop_deleted)
        (tmp_path / name).write_text("")
    _cell(tmp_path, "cs", ["ole32", "msvcrt", "kernel32", "ntdll"])
    _git(tmp_path, "add", ".")
    _git(tmp_path, "commit", "-qm", "c")
    cml.write_text(_CARGO)
    _git(tmp_path, "commit", "-qam", "cargo")
    assert co.write(tmp_path) is False
    out = (tmp_path / "c_oracle.cmake").read_text()
    assert "set(SOURCE_C_ORACLE\n    a.c\n    b.c\n    precomp.h\n)" in out
    assert "add_executable(cs_c EXCLUDE_FROM_ALL ${SOURCE_C_ORACLE} rsrc.rc)" in out
    assert "add_importlibs(cs_c ole32 msvcrt kernel32 ntdll)" in out
    assert "add_cd_file" not in out and "cargo" not in out
    _git(tmp_path, "commit", "-qam", "include the oracle")
    assert co.write(tmp_path, check=True) is True  # later commits do not move the source


def test_a_module_born_cargo_says_so(tmp_path):
    _git(tmp_path, "init", "-q")
    (tmp_path / "CMakeLists.txt").write_text(_CARGO)
    _git(tmp_path, "add", ".")
    _git(tmp_path, "commit", "-qm", "born cargo")
    with pytest.raises(co.OracleError, match="born in cargo form"):
        co.write(tmp_path)


def test_an_uncommitted_cargo_flip_says_commit_first(tmp_path):
    """Mid-merge (or before committing), HEAD's history has no add_cargo_module yet."""
    _git(tmp_path, "init", "-q")
    cml = tmp_path / "CMakeLists.txt"
    cml.write_text(_PLAIN_C)
    _git(tmp_path, "add", ".")
    _git(tmp_path, "commit", "-qm", "c")
    cml.write_text(_CARGO)
    with pytest.raises(co.OracleError, match="not in HEAD's copy"):
        co.write(tmp_path)


def test_the_em_dash_flip_spelling_counts_as_flipped():
    # advapi32 and setupapi spell it `# x.c — replaced by Rust (...)`; ~450 lines do.
    out = co.generate(_CML.replace("  # replaced by Rust", " — replaced by Rust"))
    assert "set(SOURCE_C_ORACLE\n    active.c\n    help.c\n    x.h\n)" in out


def test_a_library_whose_name_contains_rust_is_kept():
    out = co.generate(_CML + "add_delay_importlibs(x comdlg32 wintrust)\n")
    assert "add_delay_importlibs(x_c comdlg32 wintrust)" in out


def test_reflip_splits_a_one_line_target():
    # tftpd: `add_executable(tftpd tftpd.cpp)` before cargo; a per-line pass marked nothing.
    old = "add_executable(tftpd tftpd.cpp tftpd.rc)\nset_module_type(tftpd win32cui)\n"
    cml = "add_library(tftpd_shims OBJECT\n    # tftpd.cpp  # replaced by Rust (x)\n)\n"
    out = co.reflip(old, cml, split_one_line=True)
    assert "add_executable(tftpd\n    # tftpd.cpp  # replaced by Rust\n    tftpd.rc\n)" in out
    gen = co.generate(out)
    assert "add_executable(tftpd_c EXCLUDE_FROM_ALL" in gen and "tftpd.cpp" in gen


def test_reflip_keeps_a_list_closing_on_its_last_flipped_entry():
    """imagehlp: `modify.c)` became `# modify.c  # replaced by Rust)`, the `)` inside the
    comment, and the list never closed ("unbalanced parentheses in list(")."""
    old = "list(APPEND SOURCE\n    access.c\n    modify.c)\n\nadd_library(imagehlp MODULE ${SOURCE})\n"
    cml = "# access.c  # replaced by Rust (x)\n# modify.c  # replaced by Rust (y)\nadd_cargo_module(imagehlp)\n"
    out = co.reflip(old, cml)
    assert "    # modify.c  # replaced by Rust\n    )\n" in out
    assert [c.name for c in co.commands(out)] == ["list", "add_library"]


def test_reflip_restores_a_tu_flipped_before_the_pre_cargo_text():
    """jscript: decode.c was already Rust (`# decode.c (compiler-translated ...)`, linked as
    ${JSCRIPT_RUST_LIB}) in the text cargo replaced, so no list entry named it and jscript_c
    failed to link on the missing decode_source."""
    old = (
        "# decode.c (compiler-translated into jscript-rust/src/decode.rs)\n"
        "list(APPEND SOURCE\n    activex.c\n    array.c)\n"
        "add_library(jscript MODULE ${SOURCE})\n"
        "target_link_libraries(jscript ${JSCRIPT_RUST_LIB} uuid)\n"
    )
    cml = (
        "add_library(jscript_shims OBJECT\n"
        "    # decode.c  # replaced by Rust (x)\n"
        "    # activex.c  # replaced by Rust (y)\n"
        "    # array.c  # replaced by Rust (z)\n)\nadd_cargo_module(jscript)\n"
    )
    gen = co.generate(co.reflip(old, cml))
    assert "set(SOURCE_C_ORACLE\n    decode.c\n    activex.c\n    array.c\n)" in gen
    # ... and a TU the old text already names is not doubled.
    named = old.replace("activex.c\n", "activex.c\n    decode.c\n")
    assert co.reflip(named, cml).count("decode.c  #") == 1


def test_an_untouched_list_the_oracle_names_is_carried_into_it():
    """The cargo flip deletes `list(APPEND PCH_SKIP_SOURCE .._stubs.c)`; imagehlp_c then read an
    empty ${PCH_SKIP_SOURCE} and lost spec2def's stubs."""
    old = (
        "list(APPEND SOURCE\n    access.c\n    modify.c)\n"
        "list(APPEND PCH_SKIP_SOURCE\n    ${CMAKE_CURRENT_BINARY_DIR}/imagehlp_stubs.c)\n"
        "add_library(imagehlp MODULE ${SOURCE} ${PCH_SKIP_SOURCE} imagehlp.rc)\n"
    )
    cml = "# access.c  # replaced by Rust (x)\n# modify.c  # replaced by Rust (y)\nadd_cargo_module(imagehlp)\n"
    out = co.generate(co.reflip(old, cml))
    assert (
        "set(PCH_SKIP_SOURCE_C_ORACLE\n    ${CMAKE_CURRENT_BINARY_DIR}/imagehlp_stubs.c\n)" in out
    )
    assert "${SOURCE_C_ORACLE} ${PCH_SKIP_SOURCE_C_ORACLE} imagehlp.rc" in out


def test_a_list_named_inside_a_copied_list_is_copied_first_with_its_source_properties():
    """rpcrt4: PCH_SKIP_SOURCE holds ${RPCRT4_SEH_SOURCE}, which the flip emptied. The oracle
    configured and linked with cstub.c/ndr_stubless.c/rpc_server.c simply absent, and the
    per-source _USE_NATIVE_SEH that makes their __EXCEPT live was dropped."""
    old = (
        "list(APPEND SOURCE\n    cproxy.c)\n"
        "set(RPCRT4_SEH_SOURCE\n    cstub.c\n    rpc_server.c)\n"
        'if(ARCH STREQUAL "amd64")\n'
        "    set_source_files_properties(${RPCRT4_SEH_SOURCE} PROPERTIES\n"
        "        COMPILE_DEFINITIONS _USE_NATIVE_SEH)\n"
        "endif()\n"
        "list(APPEND PCH_SKIP_SOURCE\n    ${RPCRT4_SEH_SOURCE}\n    thunks.c)\n"
        "add_library(rpcrt4 MODULE ${SOURCE} ${PCH_SKIP_SOURCE} rpcrt4.rc)\n"
    )
    cml = (
        "# cproxy.c  # replaced by Rust (x)\n# cstub.c  # replaced by Rust (y)\n"
        "# rpc_server.c  # replaced by Rust (z)\n# thunks.c  # replaced by Rust (w)\n"
        "add_cargo_module(rpcrt4)\n"
    )
    out = co.generate(co.reflip(old, cml))
    seh = out.index("set(RPCRT4_SEH_SOURCE_C_ORACLE\n    cstub.c\n    rpc_server.c\n)")
    pch = out.index("set(PCH_SKIP_SOURCE_C_ORACLE\n    ${RPCRT4_SEH_SOURCE_C_ORACLE}\n")
    assert seh < pch  # CMake expands ${X} when set() runs
    assert "${RPCRT4_SEH_SOURCE}" not in out
    assert (
        "set_source_files_properties(${RPCRT4_SEH_SOURCE_C_ORACLE} PROPERTIES "
        "COMPILE_DEFINITIONS _USE_NATIVE_SEH)" in out
    )


def test_the_oracle_links_the_modules_registry_object_instead_of_regenerating_it():
    """sti: a second add_idl_reg_scripts declares sti_wia_r.res again and CMake refuses."""
    cml = (
        "list(APPEND SOURCE\n    # sti.c  # replaced by Rust (x)\n)\n"
        "add_library(sti MODULE ${SOURCE} sti.rc)\n"
        "set_module_type(sti win32dll)\n"
        "add_idl_reg_scripts(sti registry sti_wia.idl)\n"
    )
    out = co.generate(cml)
    assert "add_idl_reg_scripts" not in out
    assert "target_sources(sti_c PRIVATE ${CMAKE_CURRENT_BINARY_DIR}/sti_wia_r.o)" in out
    assert "add_dependencies(sti_c sti_r)" in out


def test_a_pre_flip_oracle_is_the_one_the_flip_will_write(tmp_path):
    # wined3d is wired before its purchase. The oracle of the unflipped CMakeLists must be
    # byte-identical to the flipped one's, so `port flip`'s regeneration changes nothing.
    unflipped = _CML.replace(
        "    # active.c  # replaced by Rust (sdk/lib/rust/x-rust/src/x/active.rs)", "    active.c"
    ).replace("    # help.c  # replaced by Rust (sdk/lib/rust/x-rust/src/x/help.rs)", "    help.c")
    (tmp_path / "CMakeLists.txt").write_text(unflipped)
    with pytest.raises(co.OracleError, match="nothing flipped"):
        co.write(tmp_path)
    assert co.write(tmp_path, pre_flip=True) is False
    assert (tmp_path / "c_oracle.cmake").read_text() == co.generate(_CML)
    # Once included it stays a pre-flip oracle, so --check holds between wiring and flip.
    assert co.write(tmp_path, check=True) is True


_OBJ_OLD = """\
list(APPEND PCH_SKIP_SOURCE
    # policy.cpp  # replaced by Rust
    rust_cohab_stub.c)
add_library(shlwapi MODULE ${PCH_SKIP_SOURCE} $<TARGET_OBJECTS:shlwapi_autocomp> shlwapi.rc)
add_library(shlwapi_autocomp OBJECT autocomp.cpp)
target_compile_definitions(shlwapi_autocomp PRIVATE
    $<TARGET_PROPERTY:shlwapi,COMPILE_DEFINITIONS>)
set_module_type(shlwapi win32dll UNICODE)
"""


def test_an_object_library_the_flip_removed_is_oracled_from_the_old_text():
    # shlwapi's C++ flip deleted `shlwapi_autocomp`; the oracle still linked its objects, so
    # every configure would have failed on a target that no longer exists.
    current = "# autocomp.cpp  # replaced by Rust\nadd_cargo_module(shlwapi shlwapi-cargo x)\n"
    out = co.generate(_OBJ_OLD, current)
    assert "$<TARGET_OBJECTS:shlwapi_autocomp_c>" in out
    assert "add_library(shlwapi_autocomp_c OBJECT EXCLUDE_FROM_ALL autocomp.cpp)" in out
    assert "$<TARGET_PROPERTY:shlwapi_c,COMPILE_DEFINITIONS>" in out


def test_an_object_library_that_still_exists_is_linked_as_is():
    # Still defined, so still C and still the module's own: no second copy.
    current = _OBJ_OLD.replace("# policy.cpp  # replaced by Rust", "policy.cpp")
    out = co.generate(_OBJ_OLD, current)
    assert "$<TARGET_OBJECTS:shlwapi_autocomp>" in out
    assert "shlwapi_autocomp_c" not in out


def test_an_interface_library_is_oracled_from_its_orphaned_tus():
    """`cargo-cell --interface` leaves the flipped TUs as bare comments ahead of
    `add_library(x INTERFACE)`; they are the C library's source list (setuplib_static)."""
    cml = """\
# a.c  # replaced by Rust (sdk/lib/rust/x-rust/src/a.rs)
# b.c  # replaced by Rust (sdk/lib/rust/x-rust/src/b.rs)
rust_staticlib_variant(x_rust x-rust "" TRUE)
add_library(x_static INTERFACE)
add_dependencies(x_static xdk rust_x_rust)
target_link_libraries(x_static INTERFACE ${x_rust_LIB})
add_library(x MODULE
    # main.c  # replaced by Rust (sdk/lib/rust/x-rust/src/main.rs)
    x.rc)
target_link_libraries(x x_static)
add_executable(probe EXCLUDE_FROM_ALL probe.c)
target_link_libraries(probe x_static)
"""
    out = co.generate(cml)
    assert "set(x_static_SOURCE_C_ORACLE\n    a.c\n    b.c\n)" in out
    assert "add_library(x_static_c STATIC EXCLUDE_FROM_ALL ${x_static_SOURCE_C_ORACLE})" in out
    assert "add_dependencies(x_static_c xdk)" in out
    assert "INTERFACE ${" not in out, "the Rust archive must not reach the oracle"
    assert "target_link_libraries(x_c x_static_c)" in out
    assert "target_link_libraries(probe_c x_static_c)" in out


def test_a_library_another_module_oracles_is_linked_as_its_c_copy():
    # msctf_c linked `cicero`, all Rust now with no C++ symbols; cicero has cicero_c.
    cml = """\
list(APPEND SOURCE
    # langbarmgr.cpp  # replaced by Rust
    msctf.cpp)
add_library(msctf MODULE ${SOURCE})
target_link_libraries(msctf uuid wine cicero)
"""
    out = co.generate(cml, foreign=frozenset({"cicero"}))
    assert "target_link_libraries(msctf_c uuid wine cicero_c)" in out
    # A library the module defines itself is its own business, oracled or not.
    own = cml + "add_library(cicero STATIC x.c)\n"
    assert "cicero_c" not in co.generate(own, foreign=frozenset({"cicero"}))


def test_a_list_built_in_both_branches_stays_in_its_branch():
    """dbghelp appends its host sources (compat.c) to SOURCE under `if(NOT
    CMAKE_CROSSCOMPILING)` and its DLL sources under `else()`. Hoisted, the lists were
    concatenated and dbghelp_c compiled the host-only compat.c."""
    cml = """if(NOT CMAKE_CROSSCOMPILING)
    list(APPEND SOURCE
        compat.c
        # dbghelp.c  # replaced by Rust (sdk/lib/rust/x-rust/src/dbghelp.rs)
    )
    add_library(dbghelphost ${SOURCE})
else()
    list(APPEND SOURCE
        # dbghelp.c  # replaced by Rust (sdk/lib/rust/x-rust/src/dbghelp.rs)
        # msc.c  # replaced by Rust (sdk/lib/rust/x-rust/src/msc.rs)
    )
    add_library(dbghelp MODULE ${SOURCE})
endif()
"""
    out = co.generate(cml)
    host, dll = out.split("else()")
    assert "compat.c" in host
    assert "compat.c" not in dll
    assert "msc.c" in dll and "msc.c" not in host
    # The head declares the list empty; each branch appends its own sources in place.
    assert re.search(r"set\(SOURCE_C_ORACLE\s*\)", out)


def test_a_cargo_cells_new_imports_reach_the_oracle_and_nothing_else_moves(tmp_path):
    # crypt32 at wine-11.19: the sync added ncrypt (import) and rpcrt4 (delay import) to the
    # cell. The frozen pre-cargo list must gain exactly those, keep its own spelling
    # (winspool.drv), and ignore what the cell links only for the Rust runtime.
    (tmp_path / "x-cargo").mkdir()
    (tmp_path / "x-cargo" / "build.rs").write_text(
        '.delay_import_lib("dll/win32/cryptnet/cryptnet.spec", "cryptnet.dll", "cryptnet")\n'
        '.delay_import_lib("dll/win32/rpcrt4/rpcrt4.spec", "rpcrt4.dll", "rpcrt4")\n'
        '.import_lib("dll/win32/bcrypt/bcrypt.spec", "bcrypt.dll", "bcrypt")\n'
        '.import_lib("dll/win32/ncrypt/ncrypt.spec", "ncrypt.dll", "ncrypt")\n'
        '.import_lib("x/winspool.spec", "winspool.drv", "winspool")\n'
        '.import_lib("dll/ntdll/def/ntdll.spec", "ntdll.dll", "ntdll")\n'
        '.import_lib("x/kernel32_vista.spec", "kernel32_vista.dll", "kernel32_vista")\n'
    )
    cml = "add_cargo_module(x x-cargo x.dll\n    KIND win32dll)\n"
    target, imports, delay = co.cell_imports(cml, tmp_path)
    assert (target, delay) == ("x", ["cryptnet", "rpcrt4"])
    oracle = (
        "set_module_type(x_c win32dll)\n"
        "add_delay_importlibs(x_c cryptnet)\n"
        "add_importlibs(x_c bcrypt winspool.drv)\n"
    )
    got = co.apply_cell_imports(oracle, target, imports, delay)
    assert got == (
        "set_module_type(x_c win32dll)\n"
        "add_delay_importlibs(x_c cryptnet rpcrt4)\n"
        "add_importlibs(x_c bcrypt winspool.drv ncrypt)\n"
    )
    # unchanged imports: the oracle is untouched
    assert (
        co.apply_cell_imports(oracle, target, ["bcrypt", "winspool", "ntdll"], ["cryptnet"])
        == oracle
    )


def test_a_first_delay_import_gets_its_own_line_before_the_imports(tmp_path):
    oracle = "add_importlibs(x_c msvcrt kernel32)\n"
    got = co.apply_cell_imports(oracle, "x", ["msvcrt", "kernel32"], ["rpcrt4"])
    assert got == "add_delay_importlibs(x_c rpcrt4)\nadd_importlibs(x_c msvcrt kernel32)\n"


def test_a_module_cargo_does_not_link_has_no_cell_imports(tmp_path):
    assert co.cell_imports("add_library(x OBJECT a.c)\n", tmp_path) is None


def test_a_conditional_append_stays_under_its_if():
    # uxtheme: pngsup.cpp only on a 0x600 build; the oracle hoisted it out of its `if`.
    cml = """\
list(APPEND SOURCE
    # a.c  # replaced by Rust (sdk/lib/rust/x-rust/src/x/a.rs)
    b.c)
if(DLL_EXPORT_VERSION GREATER_EQUAL 0x600)
    add_definitions(-DENABLE_PNG_SUPPORT)
    list(APPEND SOURCE
        png.cpp)
endif()
add_library(x MODULE ${SOURCE})
"""
    out = co.generate(cml)
    head, _, body = out.partition("add_library")
    assert "png.cpp" not in head.split("if(")[0]
    assert "a.c" in head and "b.c" in head
    assert (
        "if(DLL_EXPORT_VERSION GREATER_EQUAL 0x600)\nlist(APPEND SOURCE_C_ORACLE png.cpp)\nendif()"
        in out
    )
    assert out.index("list(APPEND SOURCE_C_ORACLE png.cpp)") < out.index("add_library(x_c")


def test_drop_deleted_forgets_what_an_upstream_sync_removed(tmp_path):
    # msxml3 at wine-11.23 (2026-12-10): xmlelem.c and the xslpattern grammar were deleted,
    # and the oracle, replaying the pre-cargo CMakeLists, went on naming them.
    for name in ("node.c", "xpath.c"):
        (tmp_path / name).write_text("")
    old = (
        "list(APPEND SOURCE\n"
        "    # node.c  # replaced by Rust\n"
        "    # xmlelem.c  # replaced by Rust\n"
        "    xpath.c\n"
        "    gone.c)\n"
        "FLEX_TARGET(xslpattern_scanner xslpattern.l ${CMAKE_CURRENT_BINARY_DIR}/x.yy.c)\n"
        "BISON_TARGET(xslpattern_parser xslpattern.y ${CMAKE_CURRENT_BINARY_DIR}/x.tab.c)\n"
        "ADD_FLEX_BISON_DEPENDENCY(xslpattern_scanner xslpattern_parser)\n"
        "set(PCH_SKIP_SOURCE\n"
        "    ${FLEX_xslpattern_scanner_OUTPUTS}\n"
        "    ${BISON_xslpattern_parser_OUTPUTS}\n"
        "    ${CMAKE_CURRENT_BINARY_DIR}/msxml3_stubs.c)\n"
    )

    got = co.drop_deleted(old, tmp_path)

    assert got == (
        "list(APPEND SOURCE\n"
        "    # node.c  # replaced by Rust\n"
        "    xpath.c\n"
        "    )\n"
        "set(PCH_SKIP_SOURCE\n"
        "    ${CMAKE_CURRENT_BINARY_DIR}/msxml3_stubs.c)\n"
    )
