"""Tests for profile_derive — the bindgen-island profile deriver.

Every case here is one of the two bug classes the module exists to prevent, or a false
positive it produced while being calibrated against the real tree:

* **§9.112** an incomplete island: a constant a ``switch`` dispatches on that the island
  will not carry becomes a silent catch-all ``match`` arm. Detection cases below assert the
  LOUD finding; the ``#ifndef __REACTOS__`` case asserts we do NOT cry wolf on dead code
  (a false ``DLL_WINE_PREATTACH`` alarm on the real ``snmpapi`` is what motivated it).
* **§9.108** mirroring each TU's real include set instead of a master header, and splitting
  into ``TYPES_STEM`` islands only for a pair that genuinely collides.

Fixtures are synthetic trees under ``tmp_path`` — no dependency on real repo paths, so the
tests keep working in a worktree with no build dirs.
"""

from __future__ import annotations

import re
from pathlib import Path

import pytest

from rustconv.profile_derive import (
    config_namespace_undefs,
    DerivedProfile,
    Finding,
    ProfileDeriveError,
    _interface_include_index,
    build_include_env,
    derive,
    emit_profile,
    emit_report,
    find_conflicts,
    find_switch_constants,
    header_symbols,
    is_shim_tu,
    late_includes,
    merge_prologue,
    parse_cmakelists,
    resolve_sys_crate,
    scaffold_crate,
    scan_includes,
    scan_preamble,
    to_json,
    uncomment_flipped_source_lists,
    walk_includes,
)

# ---------------------------------------------------------------------------
# fixture builder
# ---------------------------------------------------------------------------

CMAKE_USERMODE = """
include_directories(${REACTOS_SOURCE_DIR}/sdk/include/reactos/idl)
spec2def(widget.dll widget.spec ADD_IMPORTLIB)

list(APPEND SOURCE
    main.c
    helper.c
    ${CMAKE_CURRENT_BINARY_DIR}/widget_c.c)

add_library(widget MODULE ${SOURCE} widget.rc)
set_module_type(widget win32dll UNICODE)
add_importlibs(widget msvcrt kernel32 ntdll)
"""


def _tree(tmp_path: Path) -> Path:
    """A minimal fake ReactOS tree: sdk include roots + one module dir."""
    for d in ("sdk/include", "sdk/include/psdk", "sdk/include/ddk", "sdk/include/reactos/idl"):
        (tmp_path / d).mkdir(parents=True, exist_ok=True)
    (tmp_path / "dll/win32/widget").mkdir(parents=True, exist_ok=True)
    return tmp_path


def _mod(tmp_path: Path) -> Path:
    return tmp_path / "dll/win32/widget"


def _write(path: Path, text: str) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    return path


def _basic_module(tmp_path: Path, *, main_extra: str = "", cmake: str = CMAKE_USERMODE) -> Path:
    """widget.dll: main.c + helper.c compiled, orphan.c dead on disk.

    Include chain: main.c -> "precomp.h" -> <widget_defs.h> (psdk) -> <widget_base.h> (psdk)
    """
    root = _tree(tmp_path)
    mod = _mod(tmp_path)
    _write(mod / "CMakeLists.txt", cmake)
    _write(
        root / "sdk/include/psdk/widget_base.h",
        "#ifndef _WIDGET_BASE_H\n#define _WIDGET_BASE_H\ntypedef struct _WBASE { int x; } WBASE;\n"
        "#define WIDGET_BASE_OK 1\n#endif\n",
    )
    _write(
        root / "sdk/include/psdk/widget_defs.h",
        "#ifndef _WIDGET_DEFS_H\n#define _WIDGET_DEFS_H\n#include <widget_base.h>\n"
        "#define WIDGET_MODE_FAST  1\n#define WIDGET_MODE_SLOW  2\n"
        "#define WIDGET_MASK (WIDGET_MODE_FAST | WIDGET_MODE_SLOW)\n"
        "#define WIDGET_CALC(x) ((x) + 1)\n#endif\n",
    )
    _write(mod / "precomp.h", "#include <widget_defs.h>\ntypedef struct _WPRIV { int y; } WPRIV;\n")
    _write(
        mod / "main.c",
        '#define WIN32_NO_STATUS\n#include <stdarg.h>\n#include "precomp.h"\n\n'
        "int dispatch(int mode)\n{\n"
        "    switch (mode)\n    {\n"
        "        case WIDGET_MODE_FAST: return 1;\n"
        "        case WIDGET_MODE_SLOW: return 2;\n"
        "        default: return 0;\n    }\n}\n" + main_extra,
    )
    _write(mod / "helper.c", '#include "precomp.h"\nint helper(void) { return 0; }\n')
    _write(mod / "orphan.c", "int never_compiled(void) { return 1; }\n")
    return root


# ---------------------------------------------------------------------------
# CMakeLists: which TUs are ACTUALLY compiled
# ---------------------------------------------------------------------------


def test_dead_source_is_excluded_and_reported(tmp_path):
    """orphan.c exists on disk but is not in the source list — paying to translate it is
    money spent on a file nobody links (it happened last batch)."""
    root = _basic_module(tmp_path)
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    assert [p.name for p in m.compiled_tus] == ["main.c", "helper.c"]
    assert [p.name for p in m.dead_sources] == ["orphan.c"]
    assert any(f.code == "DEAD_SOURCE" for f in m.findings)


def test_a_list_set_by_an_ancestor_cmakelists_reaches_include_directories(tmp_path):
    """d3d12's `include_directories(${VKD3D_INCLUDE_DIRS})` names a list its PARENT
    CMakeLists sets; without the inherited scope vkd3d.h was "NOT FOUND". Conditional and
    function-local sets in the ancestor must not leak in."""
    root = tmp_path / "repo"
    _write(
        root / "dll/fam/CMakeLists.txt",
        "set(FAM_INC ${REACTOS_SOURCE_DIR}/vendor/fam/include\n"
        "    ${REACTOS_SOURCE_DIR}/vendor/fam/private)\n"
        'if(ARCH STREQUAL "amd64")\n  set(GUARDED ${REACTOS_SOURCE_DIR}/nope)\nendif()\n'
        "function(f)\n  set(LOCAL ${REACTOS_SOURCE_DIR}/nope)\nendfunction()\n"
        "add_subdirectory(mod)\n",
    )
    _write(
        root / "dll/fam/mod/CMakeLists.txt",
        "include_directories(${FAM_INC} ${GUARDED} ${LOCAL})\n"
        "add_library(mod MODULE main.c)\nset_module_type(mod win32dll)\n",
    )
    _write(root / "dll/fam/mod/main.c", "int x;\n")
    m = parse_cmakelists(root / "dll/fam/mod/CMakeLists.txt", root)
    assert [str(d) for d in m.include_dirs] == [
        f"{root}/vendor/fam/include",
        f"{root}/vendor/fam/private",
        "${GUARDED}",
        "${LOCAL}",
    ]


CMAKE_STATIC_SIBLING = """\
list(APPEND SOURCE helper.c orphan_is_live.c)
add_library(widget_static STATIC ${SOURCE})
add_library(widget MODULE main.c widget.rc)
target_link_libraries(widget widget_static)
set_module_type(widget nativedll)
"""


def test_sibling_target_sources_are_live_not_dead(tmp_path):
    """setuplib's shape: the .c live in a STATIC sibling linked into the module. Judged
    against the module alone they read as dead, and DEAD_SOURCE says do not pay for them."""
    root = _basic_module(tmp_path, cmake=CMAKE_STATIC_SIBLING)
    _write(_mod(tmp_path) / "orphan_is_live.c", "int live(void) { return 1; }\n")
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root, target="widget")
    assert [p.name for p in m.dead_sources] == ["orphan.c"]
    sib = [f for f in m.findings if f.code == "SIBLING_TARGET"]
    assert len(sib) == 1 and "--target widget_static" in sib[0].detail
    assert "orphan_is_live.c" in sib[0].detail and "helper.c" in sib[0].detail


def test_static_library_inherits_its_consumers_mode(tmp_path):
    root = _basic_module(tmp_path, cmake=CMAKE_STATIC_SIBLING)
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root, target="widget_static")
    assert m.is_usermode
    assert any(f.code == "MODULE_TYPE_INHERITED" for f in m.findings)
    # one consumer: the crate belongs to it (widget-rust, `widget)` arm), not widget_static
    assert m.crate_stem == "widget"


def test_generated_sources_are_kept_separate_from_translatable_ones(tmp_path):
    root = _basic_module(tmp_path)
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    assert m.generated_sources == ["widget_c.c"]  # MIDL product: stays C, never translated
    assert all("widget_c.c" not in p.name for p in m.compiled_tus)


def test_module_type_and_unicode_come_from_set_module_type(tmp_path):
    root = _basic_module(tmp_path)
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    assert m.module_type == "win32dll"
    assert m.is_usermode is True
    assert m.unicode is True


def test_kernel_module_type_flips_usermode(tmp_path):
    cmake = (
        "add_definitions(-DNDIS50_MINIPORT)\n"
        "list(APPEND SOURCE main.c helper.c)\n"
        "add_library(widget MODULE ${SOURCE})\n"
        "set_module_type(widget kernelmodedriver)\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    assert m.is_usermode is False
    assert "-DNDIS50_MINIPORT" in m.definitions


def test_the_host_arm_of_crosscompiling_is_dead(tmp_path):
    """dbghelp: `if(NOT CMAKE_CROSSCOMPILING)` builds the HOST dbghelphost with
    -DDBGHELP_STATIC_LIB; the DLL is the `else()`. The host defines leaked into its island."""
    cmake = (
        "if(NOT CMAKE_CROSSCOMPILING)\n"
        "    add_definitions(-DDBGHELP_STATIC_LIB)\n"
        "    add_library(widgethost host.c)\n"
        "else()\n"
        "    add_definitions(-DTARGET_ONLY)\n"
        "    list(APPEND SOURCE main.c helper.c)\n"
        "    add_library(widget MODULE ${SOURCE})\n"
        "    set_module_type(widget win32dll)\n"
        "endif()\n"
        "if(CMAKE_CROSSCOMPILING)\n    add_definitions(-DXC)\nelse()\n"
        "    add_definitions(-DHOST2)\nendif()\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    assert "-DTARGET_ONLY" in m.definitions and "-DXC" in m.definitions
    assert "-DDBGHELP_STATIC_LIB" not in m.definitions and "-DHOST2" not in m.definitions
    assert [p.name for p in m.compiled_tus] == ["main.c", "helper.c"]


def test_target_compile_definitions_are_picked_up(tmp_path):
    """`disk` carries its whole Win8 version profile as target_compile_definitions (no -D,
    per target). Missing it derives the wrong version-gated struct layouts."""
    cmake = (
        "list(APPEND SOURCE main.c helper.c)\n"
        "add_library(widget MODULE ${SOURCE})\n"
        "target_compile_definitions(widget PUBLIC DEBUG_USE_KDPRINT _WIN32_WINNT=0x602)\n"
        "set_module_type(widget kernelmodedriver)\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    dp = derive(_mod(tmp_path), root)
    assert "-DDEBUG_USE_KDPRINT" in dp.ver_defs
    assert "-D_WIN32_WINNT=0x602" in dp.ver_defs
    # WINVER tracks _WIN32_WINNT when the module bumps one and not the other
    assert "-DWINVER=0x602" in dp.ver_defs
    assert "-DNTDDI_VERSION=0x06020000" in dp.ver_defs


def test_a_tu_that_redefines_win32_winnt_gets_no_pinned_ntddi(tmp_path):
    """shell32's wine/shellpath.c `#define _WIN32_WINNT _WIN32_WINNT_WS03`: a pinned
    NTDDI_VERSION trips sdkddkver.h's mismatch #error; the real compile passes none."""
    cmake = (
        "list(APPEND SOURCE main.c helper.c)\n"
        "add_library(widget MODULE ${SOURCE})\n"
        "target_compile_definitions(widget PUBLIC _WIN32_WINNT=0x600)\n"
        "set_module_type(widget win32dll)\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    helper = _mod(tmp_path) / "helper.c"
    helper.write_text("#undef _WIN32_WINNT\n#define _WIN32_WINNT 0x502\n" + helper.read_text())
    dp = derive(_mod(tmp_path), root)
    assert "-D_WIN32_WINNT=0x600" in dp.ver_defs
    assert not [d for d in dp.ver_defs if d.startswith("-DNTDDI_VERSION")]


def test_interface_definitions_are_indexed_from_dot_cmake_files_too(tmp_path):
    """oldnames' _CRT_DECLARE_NONSTDC_NAMES=1 lives in sdk/lib/crt/oldnames.cmake."""
    from rustconv.profile_derive import _interface_definition_index

    _write(
        tmp_path / "sdk/lib/crt/oldnames.cmake",
        "target_compile_definitions(oldnames INTERFACE\n"
        "    _CRT_DECLARE_NONSTDC_NAMES=1 # This must be set to 1\n"
        "    _CRT_NONSTDC_NO_DEPRECATE\n    $<$<CONFIG:Debug>:DBG>)\n",
    )
    index = _interface_definition_index(tmp_path)
    assert index["oldnames"] == ("-D_CRT_DECLARE_NONSTDC_NAMES=1", "-D_CRT_NONSTDC_NO_DEPRECATE")


def test_the_cmake_walk_skips_cache_directories_wherever_they_are(tmp_path):
    """Cargo tags each target directory with CACHEDIR.TAG; a directory merely NAMED target is
    source."""
    from rustconv.profile_derive import _cmake_files

    want = []
    for rel, tagged in (("sdk/lib/a", False), ("dll/target", False), ("sdk/lib/out/x", True)):
        d = tmp_path / rel
        d.mkdir(parents=True)
        if tagged:
            (d.parent / "CACHEDIR.TAG").write_text("Signature: 8a477f597d28d172789f06886806bc55\n")
        for name in ("CMakeLists.txt", "extra.cmake"):
            (d / name).write_text("")
            if not tagged:
                want.append(d / name)
    assert sorted(_cmake_files(tmp_path)) == sorted(want)


def test_arch_conditional_sources_resolve_against_the_requested_arch(tmp_path):
    cmake = (
        "list(APPEND SOURCE main.c)\n"
        'if(ARCH STREQUAL "i386")\n    list(APPEND SOURCE helper.c)\nendif()\n'
        "add_library(widget MODULE ${SOURCE})\nset_module_type(widget win32dll)\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    i386 = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root, arch="i386")
    amd64 = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root, arch="amd64")
    assert [p.name for p in i386.compiled_tus] == ["main.c", "helper.c"]
    assert [p.name for p in amd64.compiled_tus] == ["main.c"]


def test_an_or_chain_of_arch_tests_admits_every_named_arch(tmp_path):
    """wow64's `if(ARCH STREQUAL "arm64" OR ARCH STREQUAL "amd64")` wraps its whole target;
    reading only the first test made it dead on amd64 ("no add_library() found")."""
    cmake = (
        'if(ARCH STREQUAL "arm64" OR ARCH STREQUAL "amd64")\n'
        "add_library(widget MODULE main.c)\nset_module_type(widget win32dll)\nendif()\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    for arch in ("arm64", "amd64"):
        dp = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root, arch=arch)
        assert [p.name for p in dp.compiled_tus] == ["main.c"]
    with pytest.raises(ProfileDeriveError, match="no add_library"):
        parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root, arch="i386")


def test_ambiguous_target_fails_loudly(tmp_path):
    cmake = (
        "list(APPEND SOURCE main.c)\n"
        "add_library(alpha MODULE ${SOURCE})\nset_module_type(alpha win32dll)\n"
        "add_library(beta MODULE ${SOURCE})\nset_module_type(beta win32dll)\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    with pytest.raises(ProfileDeriveError, match="pass --target"):
        parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)


def test_a_c_oracle_twin_never_owns_the_island(tmp_path):
    """wined3d's target is d3dwine (not the directory's name), and its pre-flip oracle adds
    d3dwine_c: two targets read as ambiguous although the `_c` twin can never own it."""
    cmake = (
        "list(APPEND SOURCE main.c)\n"
        "add_library(alpha MODULE ${SOURCE})\nset_module_type(alpha win32dll)\n"
        "add_library(alpha_c MODULE EXCLUDE_FROM_ALL ${SOURCE})\nset_module_type(alpha_c win32dll)\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    dp = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    assert dp.name == "alpha"


def test_missing_cmakelists_fails_loudly(tmp_path):
    with pytest.raises(ProfileDeriveError, match=re.escape("no CMakeLists.txt")):
        parse_cmakelists(tmp_path / "nope/CMakeLists.txt", tmp_path)


# ---------------------------------------------------------------------------
# include closure
# ---------------------------------------------------------------------------


def test_include_closure_follows_the_nested_chain(tmp_path):
    root = _basic_module(tmp_path)
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    env = build_include_env(root, m)
    closure = walk_includes(m.compiled_tus, env)
    names = {r.name for r in closure.headers.values()}
    assert {"precomp.h", "widget_defs.h", "widget_base.h"} <= names
    depths = {r.name: r.depth for r in closure.headers.values()}
    assert depths["precomp.h"] == 1
    assert depths["widget_defs.h"] == 2
    assert depths["widget_base.h"] == 3
    kinds = {r.name: r.kind for r in closure.headers.values()}
    assert kinds["precomp.h"] == "module"
    assert kinds["widget_defs.h"] == "sdk"


def test_quoted_include_prefers_the_includers_own_directory(tmp_path):
    """`#include "shared.h"` next to the TU must NOT resolve to the same-named SDK header."""
    root = _basic_module(tmp_path)
    _write(root / "sdk/include/psdk/shared.h", "#define WHICH 2\n")
    _write(_mod(tmp_path) / "shared.h", "#define WHICH 1\n")
    _write(_mod(tmp_path) / "helper.c", '#include "shared.h"\nint helper(void){return WHICH;}\n')
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    env = build_include_env(root, m)
    closure = walk_includes([_mod(tmp_path) / "helper.c"], env)
    hit = next(p for p, r in closure.headers.items() if r.name == "shared.h")
    assert hit == (_mod(tmp_path) / "shared.h").resolve()


def test_compile_db_include_order_outranks_the_fixed_list(tmp_path):
    """A wine module's `-I sdk/include/wine` comes before psdk, so `<commctrl.h>` is wine's."""
    root = _basic_module(tmp_path)
    _write(root / "sdk/include/psdk/commctrl.h", "#define WHICH 2\n")
    _write(root / "sdk/include/wine/commctrl.h", "#define WHICH 1\n")
    _write(_mod(tmp_path) / "helper.c", "#include <commctrl.h>\nint helper(void){return WHICH;}\n")
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    env = build_include_env(
        root, m, compile_dirs=(root / "sdk/include/wine", root / "sdk/include/psdk")
    )
    closure = walk_includes([_mod(tmp_path) / "helper.c"], env)
    hit = next(p for p, r in closure.headers.items() if r.name == "commctrl.h")
    assert hit == (root / "sdk/include/wine/commctrl.h").resolve()


def test_unresolved_include_raises_loudly(tmp_path):
    """Never emit a partial allowlist that looks complete (AGENTS.md: fail loud)."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c", "#include <nowhere_at_all.h>\nint helper(void){return 0;}\n"
    )
    with pytest.raises(ProfileDeriveError) as exc:
        derive(_mod(tmp_path), root)
    assert "nowhere_at_all.h" in str(exc.value)
    assert "--allow-unresolved" in str(exc.value)


def test_unresolved_include_can_be_demoted_to_a_finding(tmp_path):
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c", "#include <nowhere_at_all.h>\nint helper(void){return 0;}\n"
    )
    dp = derive(_mod(tmp_path), root, strict_unresolved=False)
    codes = [(f.severity, f.code) for f in dp.findings]
    assert ("error", "UNRESOLVED_INCLUDE") in codes
    assert any("nowhere_at_all.h" in u.name for u in dp.closure.unresolved)


def test_vendor_include_roots_from_the_root_cmakelists_are_searched(tmp_path):
    """`<d3dkmthk.h>` lives in vendor/libdxg/include, a root every TU gets from the root
    CMakeLists' VENDOR_INCLUDE_ROOTS; without it all of win32k failed the closure."""
    root = _basic_module(tmp_path)
    _write(root / "CMakeLists.txt", "set(VENDOR_INCLUDE_ROOTS\n    vendor/libx/include)\n")
    _write(root / "vendor/libx/include/vend.h", "#define VEND 1\n")
    _write(_mod(tmp_path) / "helper.c", "#include <vend.h>\nint helper(void){return VEND;}\n")
    dp = derive(_mod(tmp_path), root)
    assert "vend.h" not in {u.name for u in dp.closure.unresolved}


def test_a_focus_tu_is_not_blocked_by_a_siblings_unresolved_include(tmp_path):
    """user32's flipped cursoricon.c includes png.h; that says nothing about input.c."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c", "#include <nowhere_at_all.h>\nint helper(void){return 0;}\n"
    )
    with pytest.raises(ProfileDeriveError):
        derive(_mod(tmp_path), root)
    main = (_mod(tmp_path) / "main.c").resolve()
    dp = derive(_mod(tmp_path), root, focus=main)
    rel_main = main.relative_to(root.resolve()).as_posix()
    assert not [f for f in dp.blocking_errors(rel_main) if f.code == "UNRESOLVED_INCLUDE"]
    assert [f for f in dp.deferred_errors(rel_main) if f.code == "UNRESOLVED_INCLUDE"]
    helper = (_mod(tmp_path) / "helper.c").resolve()
    with pytest.raises(ProfileDeriveError):
        derive(_mod(tmp_path), root, focus=helper)


def test_a_kept_on_disk_entry_shared_from_elsewhere_resolves_against_the_repo(tmp_path):
    """user32 keeps `win32ss/user/rtl/image.c`, repo-relative, beside module-relative ones."""
    from rustconv.profile_derive import _KEPT_ON_DISK, _kept_on_disk

    root = _basic_module(tmp_path)
    _write(root / "win32ss/user/rtl/image.c", "int x;\n")
    text = f"{_KEPT_ON_DISK}\n# main.c — replaced by Rust\n# win32ss/user/rtl/image.c — replaced\n"
    kept = _kept_on_disk(text, _mod(tmp_path), root)
    assert kept == ["main.c", str(root / "win32ss/user/rtl/image.c")]


def test_kept_on_disk_block_runs_past_wrapped_prose_lines(tmp_path):
    """shell32's flip notes wrap onto prose lines; entries after them still have an owner."""
    from rustconv.profile_derive import _KEPT_ON_DISK, _kept_on_disk

    root = _basic_module(tmp_path)
    _write(_mod(tmp_path) / "late.c", "int y;\n")
    text = (
        f"{_KEPT_ON_DISK}\n# main.c — replaced by Rust; the forwarder MOVED\n"
        "# to elsewhere, so the local declaration is EXTERN_C now.\n"
        "# gone.c — a prose line naming a file that is not on disk\n"
        "# late.c — replaced by Rust\n\nadd_cargo_module(x)\n# after.c\n"
    )
    assert _kept_on_disk(text, _mod(tmp_path), root) == ["main.c", "late.c"]


def test_unresolved_include_inside_a_conditional_does_not_block(tmp_path):
    """`#ifdef _MAC #include <rpcmac.h>` is a dead platform arm, not a broken search path."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n#ifdef _SOME_OTHER_PLATFORM\n#include <mac_only.h>\n#endif\n'
        "int helper(void){return 0;}\n",
    )
    dp = derive(_mod(tmp_path), root)  # strict: must NOT raise
    assert any(u.name == "mac_only.h" and u.conditional for u in dp.closure.unresolved)
    assert not any(f.code == "UNRESOLVED_INCLUDE" and f.severity == "error" for f in dp.findings)


def test_if_zero_block_is_skipped_but_its_else_arm_is_not():
    incs = scan_includes("#if 0\n#include <dead.h>\n#else\n#include <live.h>\n#endif\n")
    assert [i.name for i in incs] == ["live.h"]


def test_ifndef_reactos_is_dead_and_its_else_arm_is_live():
    incs = scan_includes(
        "#ifndef __REACTOS__\n#include <wine.h>\n#else\n#include <ros.h>\n#endif\n"
    )
    assert [i.name for i in incs] == ["ros.h"]


def test_include_guard_does_not_mark_everything_conditional():
    text = "#ifndef _X_H\n#define _X_H\n#include <real.h>\n#endif\n"
    (inc,) = scan_includes(text)
    assert inc.conditional is False


def test_preamble_is_mirrored_verbatim_including_its_defines():
    """§9.108: a TU's own prologue is a guaranteed-legal wrapper; a master header is not."""
    lines, conditional = scan_preamble(
        "/* c */\n#define WIN32_NO_STATUS\n#include <windef.h>\n"
        '#include "precomp.h"\n\nint f(void) { return 0; }\n#include <late.h>\n'
    )
    assert lines == ["#define WIN32_NO_STATUS", "#include <windef.h>", '#include "precomp.h"']
    assert conditional is False


# ---------------------------------------------------------------------------
# §9.112 — constants a switch dispatches on
# ---------------------------------------------------------------------------


def test_switch_constants_are_found_via_tree_sitter(tmp_path):
    root = _basic_module(tmp_path)
    consts = find_switch_constants([_mod(tmp_path) / "main.c"], root)
    assert {c.ident for c in consts} == {"WIDGET_MODE_FAST", "WIDGET_MODE_SLOW"}


def test_case_label_in_a_dead_reactos_branch_is_not_audited(tmp_path):
    """The false `DLL_WINE_PREATTACH` alarm: wine's arm is inside `#ifndef __REACTOS__`."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\nint h(int r){ switch (r) {\n'
        "#ifndef __REACTOS__\n    case WINE_ONLY_REASON: return -1;\n#endif\n"
        "    case WIDGET_MODE_FAST: return 1;\n} return 0; }\n",
    )
    consts = find_switch_constants([_mod(tmp_path) / "helper.c"], root)
    assert "WINE_ONLY_REASON" not in {c.ident for c in consts}
    assert "WIDGET_MODE_FAST" in {c.ident for c in consts}


def test_a_macro_call_in_a_case_label_audits_its_arguments_not_its_name(tmp_path):
    """inetcpl: `case MAKEWPARAM(IDOK, BN_CLICKED):` -- MAKEWPARAM is no constant."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "cmd.c",
        '#include "precomp.h"\nint c(int w){ switch (w) {\n'
        "    case MAKEWPARAM(WIDGET_MODE_FAST, WIDGET_MODE_SLOW): return 1;\n} return 0; }\n",
    )
    consts = find_switch_constants([_mod(tmp_path) / "cmd.c"], root)
    assert {c.ident for c in consts} == {"WIDGET_MODE_FAST", "WIDGET_MODE_SLOW"}


def test_a_redefined_macro_only_audits_calls_its_case_definition_governs(tmp_path):
    """dinput's device.c: FE is `{ x, #x }` four times and `case x: ...` once.

    Keyed by name alone, every later `FE(GUID_XAxis)` TABLE entry became a case label and
    the module raised 26 blocking SWITCH_CONST_UNOWNED errors for arrays.
    """
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n'
        "#define FE(x) { x, #x }\n"
        "static const struct { int v; const char *n; } a[] = { FE(TABLE_A) };\n"
        "#undef FE\n"
        "int h(int r){ switch (r) {\n"
        "#define FE(x) case x: return 1\n"
        "    FE(WIDGET_MODE_FAST);\n"
        "#undef FE\n"
        "} return 0; }\n"
        "#define FE(x) { &x, #x }\n"
        "static const struct { const int *v; const char *n; } b[] = { FE(TABLE_B) };\n"
        "#undef FE\n",
    )
    idents = {c.ident for c in find_switch_constants([_mod(tmp_path) / "helper.c"], root)}
    assert idents == {"WIDGET_MODE_FAST"}


def test_case_labels_on_config_dead_lines_are_not_audited(tmp_path):
    """dinput's joystick_osx.c: 95% dead under wine config.h, yet its IOKit `kHIDUsage_*`
    arms raised 73 blocking errors -- one check called the lines dead, the other audited
    them. Including a guard macro the TU defines only INSIDE a dead block
    (joystick_linuxinput.c's HAS_PROPER_HEADER)."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n'
        "#ifdef HAVE_IOKIT\n#define HAS_PROPER\n#endif\n"
        "int h(int r){ switch (r) {\n"
        "#ifdef HAVE_IOKIT\n    case IOKIT_ONLY: return 2;\n"
        "#else\n    case WIDGET_MODE_SLOW: return 3;\n#endif\n"
        "#ifdef HAS_PROPER\n    case PROPER_ONLY: return 4;\n#endif\n"
        "#ifdef UNDECIDABLE\n    case MAYBE: return 5;\n"
        "#else\n    case MAYBE_NOT: return 6;\n#endif\n"
        "    case WIDGET_MODE_FAST: return 1;\n} return 0; }\n",
    )
    consts = find_switch_constants(
        [_mod(tmp_path) / "helper.c"], root, frozenset({"HAVE_IOKIT"}), {}
    )
    idents = {c.ident for c in consts}
    assert idents == {"WIDGET_MODE_SLOW", "WIDGET_MODE_FAST", "MAYBE", "MAYBE_NOT"}


def test_a_config_header_settles_its_own_namespace(tmp_path):
    """schannel_mbedtls.c against mbedTLS 3.6: `#ifdef MBEDTLS_ARC4_C` guards
    `case MBEDTLS_CIPHER_ARC4_128:`, and 3.x removed both, so mbedtls_config.h -- which owns
    the MBEDTLS_ namespace -- defines neither. Dead code, not a blocking unowned constant.
    A namespace no config header owns (`_M_IX86`, `FOO_C`) stays undecided."""
    inc = tmp_path / "inc"
    _write(
        inc / "mbedtls_config.h",
        "".join(f"#define MBEDTLS_OPT{i}_C\n" for i in range(12)) + "#define MBEDTLS_AES_C\n",
    )
    tu = tmp_path / "m.c"
    _write(
        tu,
        "int f(int c){ switch (c) {\n"
        "#ifdef MBEDTLS_ARC4_C\n    case MBEDTLS_CIPHER_ARC4_128: return 1;\n#endif\n"
        "#ifdef MBEDTLS_AES_C\n    case MBEDTLS_CIPHER_AES: return 2;\n#endif\n"
        "#if defined(MBEDTLS_LOCAL_C)\n    case LOCAL: return 3;\n#endif\n"
        "#ifdef FOO_C\n    case FOO: return 4;\n#endif\n"
        "#ifdef MBEDTLS_FROM_CMDLINE\n    case CMD: return 5;\n#endif\n"
        "} return 0; }\n#define MBEDTLS_LOCAL_C\n",
    )
    undefs = config_namespace_undefs([tu], [inc / "mbedtls_config.h"], ["MBEDTLS_FROM_CMDLINE=1"])
    assert undefs == frozenset({"MBEDTLS_ARC4_C"})
    idents = {c.ident for c in find_switch_constants([tu], tmp_path, undefs, {})}
    assert idents == {"MBEDTLS_CIPHER_AES", "LOCAL", "FOO", "CMD"}
    # Without an owning config nothing is decided.
    assert config_namespace_undefs([tu], [], []) == frozenset()


def test_case_labels_hidden_behind_a_function_like_macro_are_audited(tmp_path):
    """msvcrt's errno.c: all 39 arms are `ERR_CASE(x)` / `ERR_MAPS(x, y)`, no literal `case`.

    The AST walk sees unexpanded source, so before this these audited as ZERO constants —
    a clean bill of health for a file with 39 unaudited arms, which is precisely the silent
    miss the tree-sitter-only rule was chosen to avoid.
    """
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n'
        "void s(int e){ int *p; switch (e) {\n"
        "#define ERR_CASE(oserr) case oserr:\n"
        "#define ERR_MAPS(oserr, crterr) case oserr: *p = crterr; break\n"
        "    ERR_CASE(ERROR_ACCESS_DENIED)\n"
        "    ERR_MAPS(ERROR_LOCK_VIOLATION, WIDGET_EACCES);\n"
        "    default: break;\n} }\n",
    )
    idents = {c.ident for c in find_switch_constants([_mod(tmp_path) / "helper.c"], root)}
    assert "ERROR_ACCESS_DENIED" in idents
    assert "ERROR_LOCK_VIOLATION" in idents
    # the SECOND parameter of ERR_MAPS is the assigned value, not an arm
    assert "WIDGET_EACCES" not in idents
    # and the macro's own parameter names are not constants
    assert "oserr" not in idents
    assert "crterr" not in idents


def test_case_macro_with_a_parenthesised_argument_is_audited(tmp_path):
    """secur32's `_x(x) case (x): ...` and dnsapi's `X(x) case (x): return #x;`."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n'
        "const char *n(int t){ switch (t) {\n"
        "#define X(x)    case (x): return #x;\n"
        "    X(WIDGET_TYPE_A)\n"
        "    X(WIDGET_TYPE_B)\n"
        "} return 0; }\n",
    )
    idents = {c.ident for c in find_switch_constants([_mod(tmp_path) / "helper.c"], root)}
    assert {"WIDGET_TYPE_A", "WIDGET_TYPE_B"} <= idents
    assert "x" not in idents


def test_a_token_pasted_case_macro_reports_the_pasted_label(tmp_path):
    """oleaut32's recinfo.c: `#define CASE_COPY(x) case VT_ ## x:` then `CASE_COPY(I2);`.
    The arm is VT_I2. Reporting the bare argument `I2` made 15 UNOWNED errors that blocked
    every paid run in the module, about labels no match ever had."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n'
        "void c(int vt){ switch (vt) {\n"
        "#define CASE_COPY(x) \\\n"
        "    case VT_ ## x: \\\n"
        "        break\n"
        "    CASE_COPY(I2);\n"
        "    CASE_COPY(BSTR);\n"
        "#define SUFFIXED(x) case x ## _TAIL: break;\n"
        "    SUFFIXED(WIDGET)\n"
        "    default: break;\n} }\n",
    )
    idents = {c.ident for c in find_switch_constants([_mod(tmp_path) / "helper.c"], root)}
    assert {"VT_I2", "VT_BSTR", "WIDGET_TAIL"} <= idents
    assert not idents & {"I2", "BSTR", "WIDGET", "x"}


def test_multiline_case_macro_is_audited(tmp_path):
    """gdi32's `META_UNIMP(x)` spreads its body over backslash-continued lines."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n'
        "void p(int r){ switch (r) {\n"
        "#define META_UNIMP(x) case x: \\\n"
        'FIXME("record type "#x" not implemented.\\n"); \\\n'
        "break;\n"
        "    META_UNIMP(META_DRAWTEXT)\n"
        "} }\n",
    )
    idents = {c.ident for c in find_switch_constants([_mod(tmp_path) / "helper.c"], root)}
    assert "META_DRAWTEXT" in idents


def test_function_like_macro_without_a_case_body_contributes_nothing(tmp_path):
    """Only macros that actually GENERATE an arm count — not every function-like macro."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n'
        "#define MAX(a, b) ((a) > (b) ? (a) : (b))\n"
        "int h(int r){ return MAX(WIDGET_LIMIT, r); }\n",
    )
    idents = {c.ident for c in find_switch_constants([_mod(tmp_path) / "helper.c"], root)}
    assert "WIDGET_LIMIT" not in idents


def test_reachable_const_owner_is_force_added_to_the_allowlist(tmp_path):
    """The §9.112 prophylactic: allowlist the header owning any switch constant."""
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    owners = {o.ident: o for o in dp.const_owners}
    assert owners["WIDGET_MODE_FAST"].owner is not None
    assert owners["WIDGET_MODE_FAST"].owner.name == "widget_defs.h"
    assert owners["WIDGET_MODE_FAST"].allowlisted is True
    assert any("widget_defs" in rx for rx in dp.allow_files)


def test_unreachable_switch_constant_is_a_loud_finding(tmp_path):
    """No header in the closure defines it -> the match arm silently matches EVERYTHING."""
    root = _basic_module(tmp_path)
    # WIDGET_MODE_TURBO lives in a header the module never includes
    _write(root / "sdk/include/psdk/widget_extra.h", "#define WIDGET_MODE_TURBO 3\n")
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\nint h(int m){ switch (m) { case WIDGET_MODE_TURBO: return 3; } '
        "return 0; }\n",
    )
    dp = derive(_mod(tmp_path), root)
    bad = [f for f in dp.findings if f.code == "SWITCH_CONST_UNOWNED"]
    assert len(bad) == 1
    assert "WIDGET_MODE_TURBO" in bad[0].detail
    assert bad[0].severity == "error"
    assert dp.errors, "an unowned switch constant must make the run non-zero"


def test_an_unowned_switch_constant_blocks_only_the_tu_that_uses_it(tmp_path):
    """The catch-all arm is in helper.c's match; it is a reason not to buy helper.c, not
    main.c. Module-wide, it blocked oleaut32's whole wine-11.19 re-buy over recinfo.c."""
    root = _basic_module(tmp_path)
    _write(root / "sdk/include/psdk/widget_extra.h", "#define WIDGET_MODE_TURBO 3\n")
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\nint h(int m){ switch (m) { case WIDGET_MODE_TURBO: return 3; } '
        "return 0; }\n",
    )
    dp = derive(_mod(tmp_path), root)
    bad = [f for f in dp.errors if f.code == "SWITCH_CONST_UNOWNED"]
    assert len(bad) == 1
    helper = bad[0].subject
    assert helper is not None and helper.endswith("helper.c")
    assert bad[0] in dp.blocking_errors(helper)
    assert bad[0] not in dp.blocking_errors(helper.replace("helper.c", "main.c"))
    assert bad[0] in dp.blocking_errors()  # a bare report still counts it


def test_function_like_macro_in_a_case_label_is_flagged_not_blocking(tmp_path):
    """bindgen emits no constant for a function-like macro, so allowlisting is not enough --
    but a call-shaped pattern cannot become a silent catch-all (rustc rejects it), so it
    warns rather than blocking the module."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\nint h(int m){ switch (m) { case WIDGET_CALC: return 1; } '
        "return 0; }\n",
    )
    dp = derive(_mod(tmp_path), root)
    hits = [f for f in dp.findings if f.code == "SWITCH_CONST_NOT_BINDGENABLE"]
    assert hits and all(f.severity == "warn" for f in hits)


def test_sys_crate_consts_carries_bindgen_enum_members_by_bare_name(tmp_path):
    """bindgen names an enumerator `<type>_<member>`; the bare member the C switches on is
    still carried (port resolve aliases it), so it must not read as missing."""
    from rustconv.profile_derive import sys_crate_consts

    src = tmp_path / "sdk/lib/rust/ntkrnl-sys/src"
    src.mkdir(parents=True)
    (src / "bindgen_i386.rs").write_text(
        "pub const _DEVICE_USAGE_NOTIFICATION_TYPE_DeviceUsageTypeHibernation:\n"
        "    _DEVICE_USAGE_NOTIFICATION_TYPE = 2;\n"
        "pub const PLAIN: u32 = 1;\n"
    )
    got = sys_crate_consts(tmp_path, usermode=False, arch="i386")
    assert got["DeviceUsageTypeHibernation"] == "bindgen_i386"
    assert got["PLAIN"] == "bindgen_i386"


def test_sys_enum_members_carried_only_prefixed_are_reported(tmp_path):
    """A kernel module's DDK enums all come from ntkrnl-sys. Treating "in the -sys crate" as
    resolved recorded no switch_enums for any kernel module, so pciidex's bare
    `BusQueryDeviceID =>` was never aliased and bound every IRP_MN_QUERY_ID."""
    from rustconv.profile_derive import sys_crate_consts

    src = tmp_path / "sdk/lib/rust/ntkrnl-sys/src"
    src.mkdir(parents=True)
    (src / "bindgen_i386.rs").write_text(
        "pub const _BUS_QUERY_ID_TYPE_BusQueryDeviceID: _BUS_QUERY_ID_TYPE = 0;\n"
        "pub const _BOTH_Both: _BOTH = 0;\npub const Both: u32 = 0;\n"
    )
    prefixes: dict[str, str] = {}
    sys_crate_consts(tmp_path, usermode=False, arch="i386", enum_prefixes=prefixes)
    assert prefixes == {"BusQueryDeviceID": "_BUS_QUERY_ID_TYPE"}


def test_macro_expression_const_is_flagged_for_verification(tmp_path):
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\nint h(int m){ switch (m) { case WIDGET_MASK: return 1; } '
        "return 0; }\n",
    )
    dp = derive(_mod(tmp_path), root)
    assert any(f.code == "SWITCH_CONST_EXPRESSION" for f in dp.findings)


def test_tu_local_const_needs_no_island_change(tmp_path):
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n#define LOCAL_MODE 7\n'
        "int h(int m){ switch (m) { case LOCAL_MODE: return 7; } return 0; }\n",
    )
    dp = derive(_mod(tmp_path), root)
    owner = next(o for o in dp.const_owners if o.ident == "LOCAL_MODE")
    assert owner.owner_kind == "tu-local"
    assert any(f.code == "SWITCH_CONST_TU_LOCAL" for f in dp.findings)
    assert not dp.errors


def test_header_symbols_sees_a_comment_wrapped_enum_member(tmp_path):
    # setuplib's fsutil.h, verbatim shape: the member was reported UNOWNED.
    h = tmp_path / "fsutil.h"
    h.write_text(
        "typedef enum _FSVOLNOTIFY\n{\n    FSVOLNOTIFY_CHECKERROR,\n"
        "    /**/ChangeSystemPartition/**/ // FIXME: Deprecate!\n} FSVOLNOTIFY;\n"
    )
    syms = header_symbols(h, frozenset({"ChangeSystemPartition"}))
    assert syms["ChangeSystemPartition"][0] == "enum"


def test_header_symbols_classifies_macro_kinds(tmp_path):
    h = _write(
        tmp_path / "h.h",
        "#define LIT 0x10\n#define EXPR (LIT | 1)\n#define FN(x) ((x)+1)\n"
        "enum _E { E_ONE = 1, E_TWO };\n",
    )
    syms = header_symbols(h)
    assert syms["LIT"][0] == "literal"
    assert syms["EXPR"][0] == "expression"
    assert syms["FN"][0] == "function-like"
    assert syms["E_ONE"][0] == "enum"
    # the targeted (single-alternation) fast path must agree with the full scan
    assert header_symbols(h, frozenset({"LIT", "FN"})).keys() == {"LIT", "FN"}


def test_header_symbols_owns_a_cxx_const(tmp_path):
    # browseui's internettoolbar.h: a legal C++ case label that neither the macro nor the enum
    # scan saw, so the module was blocked on a false SWITCH_CONST_UNOWNED.
    h = _write(tmp_path / "itb.h", "static const int gViewsCommandID = FCIDM_SHVIEW_AUTOARRANGE;\n")
    assert header_symbols(h, frozenset({"gViewsCommandID"}))["gViewsCommandID"] == (
        "cxx-const",
        "FCIDM_SHVIEW_AUTOARRANGE",
    )
    assert header_symbols(h)["gViewsCommandID"][0] == "cxx-const"


def test_header_symbols_owns_a_cxx_scoped_enum(tmp_path):
    # certmgr's `case StoreType::User:` reaches the case scan as `StoreType`; the header's
    # `enum class StoreType` owns it, so it is not a blocking SWITCH_CONST_UNOWNED.
    h = _write(tmp_path / "CStoreList.hpp", "enum class StoreType\n{\n    User,\n};\n")
    assert header_symbols(h, frozenset({"StoreType"}))["StoreType"][0] == "cxx-scoped-enum"
    assert header_symbols(h)["StoreType"][0] == "cxx-scoped-enum"


def test_targeted_scan_is_not_fooled_by_a_prefix_identifier(tmp_path):
    """Regression, found on the real afd/tdihelpers closure: alternation is first-match-wins,
    so `TDI_ADDRESS_TYPE_IP` swallowed the `#define TDI_ADDRESS_TYPE_IPX` line and IPX was
    reported UNOWNED — a FALSE §9.112 alarm on a constant defined two lines from its sibling.
    """
    h = _write(
        tmp_path / "tdi.h",
        "#define TDI_ADDRESS_TYPE_IP                 2\n"
        "#define TDI_ADDRESS_TYPE_IPX                6\n",
    )
    syms = header_symbols(h, frozenset({"TDI_ADDRESS_TYPE_IP", "TDI_ADDRESS_TYPE_IPX"}))
    assert syms["TDI_ADDRESS_TYPE_IP"] == ("literal", "2")
    assert syms["TDI_ADDRESS_TYPE_IPX"] == ("literal", "6")


# ---------------------------------------------------------------------------
# §9.108 — genuine conflicts get separate islands, co-reachable ones do not
# ---------------------------------------------------------------------------


def test_anonymous_aggregate_macro_is_not_a_type_definition(tmp_path):
    """Regression, found on the real wldap32 closure: `} DUMMYUNIONNAME;` closes an inline
    union FIELD. Counting it as a type made every header with an anonymous union "conflict"
    with every other one and proposed a bogus 3-island split."""
    root = _basic_module(tmp_path)
    body = (
        "typedef struct _THING {\n    union {\n        int a;\n        long b;\n"
        "    } DUMMYUNIONNAME;\n} THING;\n"
    )
    _write(root / "sdk/include/psdk/one.h", body)
    _write(
        root / "sdk/include/psdk/two.h",
        body.replace("_THING", "_OTHER").replace("} THING", "} OTHER"),
    )
    _write(_mod(tmp_path) / "main.c", "#include <one.h>\nint main_fn(void){return 0;}\n")
    _write(_mod(tmp_path) / "helper.c", "#include <two.h>\nint helper(void){return 0;}\n")
    dp = derive(_mod(tmp_path), root)
    assert len(dp.islands) == 1
    assert not any(f.code == "HEADER_CONFLICT" for f in dp.findings)


def test_last_enum_member_without_a_trailing_comma_is_still_found(tmp_path):
    """Regression, found on the real samlib closure: ntsam.h's `DomainDisplayServer` is the
    last enumerator, so its `}` is on the NEXT line — a same-line-only separator match
    reported it UNOWNED, i.e. a false §9.112 alarm."""
    h = _write(
        tmp_path / "ntsam.h",
        "typedef enum _DDI\n{\n    DomainDisplayUser = 1,\n    DomainDisplayGroup,\n"
        "    DomainDisplayServer\n} DDI, *PDDI;\n",
    )
    syms = header_symbols(h, frozenset({"DomainDisplayServer", "DomainDisplayGroup"}))
    assert syms["DomainDisplayServer"][0] == "enum"
    assert syms["DomainDisplayGroup"][0] == "enum"


def test_genuine_conflict_proposes_a_types_stem_split(tmp_path):
    """Two MIDL-ish headers redeclaring the same struct, and no TU includes both."""
    root = _basic_module(tmp_path)
    _write(
        root / "sdk/include/psdk/alpha_c.h",
        "typedef struct _SERVER_INFO_100 { int a; } SERVER_INFO_100;\n",
    )
    _write(
        root / "sdk/include/psdk/beta_c.h",
        "typedef struct _SERVER_INFO_100 { long b; } SERVER_INFO_100;\n",
    )
    _write(_mod(tmp_path) / "main.c", "#include <alpha_c.h>\nint main_fn(void){return 0;}\n")
    _write(_mod(tmp_path) / "helper.c", "#include <beta_c.h>\nint helper(void){return 0;}\n")
    dp = derive(_mod(tmp_path), root)
    assert len(dp.islands) == 2
    assert {i.stem for i in dp.islands} == {"types", "types_1"}
    assert any(f.code == "HEADER_CONFLICT" for f in dp.findings)
    assert any(f.code == "TYPES_STEM_SPLIT" for f in dp.findings)
    text = emit_profile(dp)
    assert "TYPES_STEM=types_1" in text
    # each island gets its OWN wrapper: emitting the UNION would rebuild the exact
    # redefinition wall the split exists to avoid (§9.108)
    wrappers = ["\n".join(i.wrapper_inc) for i in dp.islands]
    assert sum("alpha_c.h" in w for w in wrappers) == 1
    assert sum("beta_c.h" in w for w in wrappers) == 1
    assert not any("alpha_c.h" in w and "beta_c.h" in w for w in wrappers)
    assert 'case "$DRIVER" in' in text and "widget-types_1)" in text
    assert "OUT_CRATE_DIR=" in text  # both islands land in the one crate (netapi32 shape)


@pytest.mark.parametrize("guarded", [False, True])
def test_an_unguarded_sdk_header_quoted_twice_is_included_once(tmp_path, guarded):
    """qedit: nullrenderer.c includes "wine/strmbase.h", the others reach it via
    "qedit_private.h". strmbase.h (under sdk/include, not the module) has no guard."""
    root = _tree(tmp_path)
    _write(_mod(tmp_path) / "CMakeLists.txt", CMAKE_USERMODE)
    body = "struct shared_s { int a; };\n"
    if guarded:
        body = "#ifndef _SHARED_H\n#define _SHARED_H\n" + body + "#endif\n"
    _write(root / "sdk/include/wine/shared.h", body)
    _write(_mod(tmp_path) / "priv.h", '#include "wine/shared.h"\n')
    _write(_mod(tmp_path) / "main.c", '#include "priv.h"\nint main_fn(void){return 0;}\n')
    _write(_mod(tmp_path) / "helper.c", '#include "wine/shared.h"\nint helper(void){return 0;}\n')
    dp = derive(_mod(tmp_path), root)
    wrapper = "\n".join(dp.islands[0].wrapper_inc)
    # A guarded header is harmless twice and stays exactly as the TUs spelled it.
    assert ("wine/shared.h" in wrapper) is guarded
    assert any(f.code == "UNGUARDED_REINCLUDE_DROPPED" for f in dp.findings) is not guarded
    assert '"priv.h"' in wrapper


def test_a_wine_library_header_named_by_the_module_is_allowlisted(tmp_path):
    """wine/strmbase.h is a static library's interface, not platform: qedit's island needs it."""
    root = _tree(tmp_path)
    _write(_mod(tmp_path) / "CMakeLists.txt", CMAKE_USERMODE)
    _write(root / "sdk/include/wine/strmbase.h", "struct strmbase_pin_ops { int a; };\n")
    _write(root / "sdk/include/wine/debug.h", "struct __wine_debug_channel { int b; };\n")
    _write(
        _mod(tmp_path) / "main.c",
        '#include "wine/strmbase.h"\n#include "wine/debug.h"\nint main_fn(void){return 0;}\n',
    )
    _write(_mod(tmp_path) / "helper.c", "int helper(void){return 0;}\n")
    text = emit_profile(derive(_mod(tmp_path), root))
    allow = [ln for ln in text.splitlines() if "--allowlist-file" in ln]
    assert any("strmbase" in ln for ln in allow)
    assert not any("debug" in ln for ln in allow)  # still the -sys crate's


def test_co_reachable_headers_are_not_a_conflict(tmp_path):
    """If one .c includes both and compiles, the pair is compatible by construction (§9.108)."""
    root = _basic_module(tmp_path)
    _write(
        root / "sdk/include/psdk/a.h",
        "#ifndef _T\n#define _T\ntypedef struct _T { int a; } T;\n#endif\n",
    )
    _write(
        root / "sdk/include/psdk/b.h",
        "#ifndef _T\n#define _T\ntypedef struct _T { int a; } T;\n#endif\n",
    )
    _write(
        _mod(tmp_path) / "main.c", "#include <a.h>\n#include <b.h>\nint main_fn(void){return 0;}\n"
    )
    _write(_mod(tmp_path) / "helper.c", "#include <b.h>\nint helper(void){return 0;}\n")
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    env = build_include_env(root, m)
    closure = walk_includes(m.compiled_tus, env)
    assert find_conflicts(closure, sorted(closure.headers)) == []


# ---------------------------------------------------------------------------
# emission
# ---------------------------------------------------------------------------


def test_emitted_profile_uses_gen_driver_types_vocabulary(tmp_path):
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    text = emit_profile(dp)
    assert "  widget)" in text
    assert "USERMODE=1" in text
    assert "BLOCKLIST_FUNCS=1" in text
    assert 'DRIVER_DIR="${SRC}/dll/win32/widget"' in text
    assert "WRAPPER_INC=$'" in text
    assert "#define WIN32_NO_STATUS" in text  # the TU's prologue, mirrored verbatim
    assert "ALLOW_FILES=(" in text and text.rstrip().endswith(";;")
    assert "--allowlist-file '.*widget[/\\\\].*\\.h'" in text
    assert "-DUNICODE" in text and "-D_UNICODE" in text  # from set_module_type(... UNICODE)
    assert "-DNTDDI_VERSION=" in text


def test_report_and_json_carry_the_evidence(tmp_path):
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    report = emit_report(dp)
    assert "orphan.c" in report  # dead source is visible
    assert "switch-constant audit" in report
    assert "precomp.h" in report
    blob = to_json(dp)
    assert blob["module"] == "widget"
    assert blob["usermode"] is True
    assert "dll/win32/widget/orphan.c" in blob["dead_sources"]
    assert any(h["name"] == "widget_base.h" for h in blob["closure"])
    assert blob["switch_constants"][0]["owner"].endswith("widget_defs.h")


def test_no_build_dir_is_reported_not_hidden(tmp_path):
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    codes = {f.code for f in dp.findings}
    assert "NO_BUILD_DIR" in codes  # generated MIDL headers cannot be resolved
    assert "NO_COMPILE_DB" in codes  # VER_DEFS are heuristic, and the report says so


# ---------------------------------------------------------------------------
# crate scaffold
# ---------------------------------------------------------------------------


def test_scaffold_writes_the_crate_skeleton(tmp_path):
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    out = tmp_path / "widget-rust"
    written = scaffold_crate(dp, out)
    assert {p.relative_to(out).as_posix() for p in written} >= {
        "Cargo.toml",
        "src/lib.rs",
        "src/prelude.rs",
        "src/types.rs",
        "src/types_i386.rs",
        "src/types_amd64.rs",
        "src/types_arm64.rs",
    }
    cargo = (out / "Cargo.toml").read_text()
    assert 'name = "widget-rust"' in cargo
    assert 'features = ["user"]' in cargo and "ntdll-sys" in cargo
    lib = (out / "src/lib.rs").read_text()
    assert "pub mod main;" in lib and "pub mod helper;" in lib
    assert "#[panic_handler]" in lib and "fn rust_eh_personality" not in lib
    # an ungenerated island must FAIL the build loudly, never compile as an empty module
    assert "compile_error!" in (out / "src/types_i386.rs").read_text()


def _cpp_module(tmp_path):
    """widget.dll with one C++ TU: the island must parse as C++, the crate gets atlclasses-rust."""
    root = _basic_module(tmp_path, cmake=CMAKE_USERMODE.replace("helper.c", "helper.cpp"))
    _write(_mod(tmp_path) / "helper.cpp", "int helper(void){return 0;}\n")
    return root


def test_cpp_module_island_parses_as_cpp(tmp_path):
    root = _cpp_module(tmp_path)
    assert "LANG_ARGS=( -x c++ -std=gnu++17 )" in emit_profile(derive(_mod(tmp_path), root))
    # and a pure-C module does not get it
    assert "LANG_ARGS" not in emit_profile(derive(_mod(tmp_path), _basic_module(tmp_path)))


def test_cpp_module_scaffold_wires_atl_rust(tmp_path):
    root = _cpp_module(tmp_path)
    out = tmp_path / "widget-rust"
    scaffold_crate(derive(_mod(tmp_path), root), out)
    assert 'atlclasses-rust = { path = "../atlclasses-rust" }' in (out / "Cargo.toml").read_text()
    prelude = (out / "src/prelude.rs").read_text()
    assert (
        "pub use atl_rust::{atl_format," in prelude
        and "CStringW, POSITION, _AtlBaseModule}" in prelude
    )


def test_a_module_calling_atladvise_imports_the_connection_point_helpers(tmp_path):
    """shellfind's CSearchBar calls AtlAdvise (and nothing else from atlcom.h's connection
    points): `port resolve` found it defined nowhere, because only an IConnectionPointImpl
    base or a CComDynamicUnkArray brought atl_rust::connpt into the prelude."""
    root = _cpp_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.cpp",
        "int helper(void *cp, void *me, unsigned long *c)\n"
        "{ return AtlAdvise(cp, me, DIID_X, c); }\n",
    )
    out = tmp_path / "widget-rust"
    scaffold_crate(derive(_mod(tmp_path), root), out)
    prelude = (out / "src/prelude.rs").read_text()
    assert "pub use atl_rust::connpt::{AtlAdvise, AtlUnadvise, CComDynamicUnkArray};" in prelude
    # A module with no connection point imports none of it.
    root = _cpp_module(tmp_path / "plain")
    out = tmp_path / "plain" / "widget-rust"
    scaffold_crate(derive(_mod(tmp_path / "plain"), root), out)
    assert "atl_rust::connpt" not in (out / "src/prelude.rs").read_text()


def test_scaffold_refuses_to_clobber(tmp_path):
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    out = tmp_path / "widget-rust"
    scaffold_crate(dp, out)
    with pytest.raises(ProfileDeriveError, match="refusing to overwrite"):
        scaffold_crate(dp, out)


def test_scaffold_never_replaces_a_real_island_with_a_placeholder(tmp_path):
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    out = tmp_path / "widget-rust"
    (out / "src").mkdir(parents=True)
    real = out / "src/types_i386.rs"
    real.write_text("// a REAL gen_driver_types.sh island\npub struct WPRIV { pub y: i32 }\n")
    scaffold_crate(dp, out)
    assert "REAL gen_driver_types.sh island" in real.read_text()


def test_scaffold_runs_after_gen_driver_types(tmp_path):
    """The two steps must be order-insensitive.

    gen_driver_types.sh writes src/types.rs (the per-arch dispatch stub) as well as the
    islands. It used to abort the whole scaffold — over a stub whose content is identical
    either way — so a module whose island was generated first could not be scaffolded at all.
    """
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    out = tmp_path / "widget-rust"
    (out / "src").mkdir(parents=True)
    dispatch = out / "src/types.rs"
    dispatch.write_text('#[path = "types_i386.rs"] mod types_arch;\n')
    for arch in ("i386", "amd64", "arm64"):
        (out / f"src/types_{arch}.rs").write_text(f"// REAL island {arch}\n")

    kept: list[Path] = []
    written = scaffold_crate(dp, out, kept=kept)

    # the crate skeleton still gets written...
    assert {p.relative_to(out).as_posix() for p in written} >= {
        "Cargo.toml",
        "src/lib.rs",
        "src/prelude.rs",
    }
    # ...and every gen_driver_types.sh output survives byte-for-byte, reported not silent
    assert dispatch.read_text() == '#[path = "types_i386.rs"] mod types_arch;\n'
    assert "REAL island arm64" in (out / "src/types_arm64.rs").read_text()
    assert {p.relative_to(out).as_posix() for p in kept} == {
        "src/types.rs",
        "src/types_i386.rs",
        "src/types_amd64.rs",
        "src/types_arm64.rs",
    }


def test_a_refused_scaffold_writes_nothing_at_all(tmp_path):
    """Atomicity: a refusal must not leave a partial crate behind.

    It used to write Cargo.toml, lib.rs and prelude.rs and only THEN hit the conflict, so the
    retry failed on Cargo.toml — the tool wedged against its own output, reporting it as a
    pre-existing file the caller had to resolve.
    """
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    out = tmp_path / "widget-rust"
    (out / "src").mkdir(parents=True)
    # a conflict on the LAST-planned kind of file, so anything non-atomic writes the earlier ones
    (out / "src/lib.rs").write_text("// pre-existing\n")

    with pytest.raises(ProfileDeriveError, match="refusing to overwrite"):
        scaffold_crate(dp, out)

    survivors = {p.relative_to(out).as_posix() for p in out.rglob("*") if p.is_file()}
    assert survivors == {"src/lib.rs"}
    assert not (out / "Cargo.toml").exists()


def test_scaffold_still_refuses_to_clobber_hand_written_files(tmp_path):
    """The keep-existing carve-out is ONLY for gen_driver_types.sh's files."""
    root = _basic_module(tmp_path)
    dp = derive(_mod(tmp_path), root)
    out = tmp_path / "widget-rust"
    (out / "src").mkdir(parents=True)
    (out / "src/prelude.rs").write_text("// hand-written substrate, do not lose\n")
    with pytest.raises(ProfileDeriveError, match="refusing to overwrite"):
        scaffold_crate(dp, out)
    assert "hand-written substrate" in (out / "src/prelude.rs").read_text()


def test_kernel_scaffold_depends_on_ntkrnl_sys(tmp_path):
    cmake = (
        "list(APPEND SOURCE main.c helper.c)\n"
        "add_library(widget MODULE ${SOURCE})\nset_module_type(widget kernelmodedriver)\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    dp = derive(_mod(tmp_path), root)
    out = tmp_path / "widget-rust"
    scaffold_crate(dp, out)
    cargo = (out / "Cargo.toml").read_text()
    assert 'features = ["kernel"]' in cargo and "ntkrnl-sys" in cargo
    assert "USERMODE=0" in emit_profile(dp)
    # A kernel DPRINT1 prints too: win32macros' (DbgPrint is cdecl in ntoskrnl as in
    # ntdll), never a local no-op that drops every diagnostic.
    assert "win32macros-rust" in cargo
    assert "macro_rules! DPRINT1" not in (out / "src/prelude.rs").read_text()


# --------------------------------------------------------------------------- #
# "no in-tree .c" has two causes; and a fail-loud must name a real flag
# --------------------------------------------------------------------------- #


def test_no_c_points_at_the_sibling_target_that_owns_the_sources(tmp_path):
    """A cohab/static-lib module is NOT a Rust-flipped one, and must not be called one.

    msvcrt is the real case: the `msvcrt` MODULE target compiles only generated stubs +
    .rc, while `msvcrt_static` owns all 32 .c. Telling that user "an already-Rust-flipped
    module looks exactly like this, go read git history" sends them the wrong way — and
    is doubly wrong for a whole-archive cohab module, whose .c stay compiled forever.
    """
    cmake = (
        "list(APPEND SOURCE main.c helper.c)\n"
        "add_library(widget_static ${SOURCE})\n"
        "add_library(widget MODULE widget.rc)\n"
        "set_module_type(widget win32dll)\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    with pytest.raises(ProfileDeriveError) as e:
        derive(_mod(tmp_path), root, target="widget")
    msg = str(e.value)
    assert "widget_static" in msg
    assert "--target widget_static" in msg
    assert "already-Rust-flipped" not in msg


def test_usermode_override_exists_for_a_target_with_no_set_module_type(tmp_path):
    """The error used to name `--usermode/--kernel`, which the argparser did not define.

    A fail-loud whose remedy is fictional is worse than no message. A static library
    shared between DLLs never calls set_module_type(), and it is exactly that target
    which owns the C in a cohab module — so the flag has to exist.
    """
    cmake = "list(APPEND SOURCE main.c helper.c)\nadd_library(widget_static ${SOURCE})\n"
    root = _basic_module(tmp_path, cmake=cmake)

    with pytest.raises(ProfileDeriveError, match="--usermode or --kernel"):
        emit_profile(derive(_mod(tmp_path), root, target="widget_static"))

    assert "USERMODE=1" in emit_profile(
        derive(_mod(tmp_path), root, target="widget_static", usermode=True)
    )
    assert "USERMODE=0" in emit_profile(
        derive(_mod(tmp_path), root, target="widget_static", usermode=False)
    )


# ---------------------------------------------------------------------------
# The generator's include set is not our search path
# ---------------------------------------------------------------------------


class TestGeneratorBaseIncludes:
    """An -I we resolve through must be EMITTED unless gen_driver_types.sh already
    passes it. Conflating the two produced a profile that could not generate:
    wldap32 includes "config.h", which lives only in sdk/include/wine, and the
    derived profile omitted that -I because our own search list mentions it —
    bindgen then died with `'config.h' file not found`."""

    def _db(self, tmp_path: Path, inc_dirs: list[str]) -> None:
        import json

        build = tmp_path / "build-i386"
        build.mkdir(exist_ok=True)
        incs = " ".join(f"-I/tmp/vibeos/{d}" for d in inc_dirs)
        build.joinpath("compile_commands.json").write_text(
            json.dumps(
                [
                    {
                        "directory": "/tmp/vibeos/build-i386",
                        "file": f"/tmp/vibeos/dll/win32/widget/{stem}.c",
                        "command": f"clang {incs} -c /tmp/vibeos/dll/win32/widget/{stem}.c",
                    }
                    for stem in ("main", "helper")
                ]
            )
        )

    def test_a_subdirectory_tus_own_dir_is_searched(self, tmp_path: Path):
        """reactos.exe's spapisup/fileqsup.c includes "../../usetup/spapisup/cabinet.h",
        which resolves only from spapisup/. The wrapper mirrored it from the module
        directory and bindgen died: 'file not found'."""
        cmake = CMAKE_USERMODE.replace("    helper.c\n", "    helper.c\n    sub/fileq.c\n")
        root = _basic_module(tmp_path, cmake=cmake)
        _write(root / "dll/shared/cab.h", "typedef struct _CAB { int z; } CAB;\n")
        fileq = '#include "../../shared/cab.h"\nint fq(void) { return 0; }\n'
        _write(_mod(tmp_path) / "sub/fileq.c", fileq)
        dp = derive(_mod(tmp_path), root)
        sub, top = '-I"${SRC}/dll/win32/widget/sub"', '-I"${SRC}/dll/win32/widget"'
        assert sub in dp.extra_inc, dp.extra_inc
        assert dp.extra_inc.index(sub) > dp.extra_inc.index(top), "the module dir wins a bare name"

    def test_a_dir_the_generator_lacks_is_emitted(self, tmp_path: Path):
        root = _basic_module(tmp_path)
        (root / "sdk/include/wine").mkdir(parents=True, exist_ok=True)
        # wine BEFORE sdk/include, exactly as wldap32's real command orders it
        self._db(tmp_path, ["dll/win32/widget", "sdk/include/wine", "sdk/include"])
        dp = derive(_mod(tmp_path), root)
        assert any("sdk/include/wine" in e for e in dp.extra_inc), dp.extra_inc
        assert not any("sdk/include/wine" in e for e in dp.late_inc)

    def test_the_same_dir_ranked_late_goes_to_late_inc(self, tmp_path: Path):
        """samlib's ordering: hoisting wine ahead of the SDK resolves <winioctl.h> to
        the wine copy and collides with ndk/iotypes.h."""
        root = _basic_module(tmp_path)
        (root / "sdk/include/wine").mkdir(parents=True, exist_ok=True)
        self._db(tmp_path, ["dll/win32/widget", "sdk/include", "sdk/include/wine"])
        dp = derive(_mod(tmp_path), root)
        assert any("sdk/include/wine" in e for e in dp.late_inc), dp.late_inc
        assert not any("sdk/include/wine" in e for e in dp.extra_inc)

    def test_an_isystem_dir_is_read_like_an_I_dir(self, tmp_path: Path):
        """CMake spells an INTERFACE library's include dirs `-isystem <dir>`. Reading only
        `-I` lost browseui's atl_classes (sdk/lib/atl) and derive could not find atlstr.h."""
        import json

        from rustconv.profile_derive import load_compile_db

        root = _basic_module(tmp_path)
        (root / "sdk/lib/atl").mkdir(parents=True, exist_ok=True)
        build = tmp_path / "build-i386"
        build.mkdir(exist_ok=True)
        build.joinpath("compile_commands.json").write_text(
            json.dumps(
                [
                    {
                        "directory": "/tmp/vibeos/build-i386",
                        "file": f"/tmp/vibeos/dll/win32/widget/{stem}.c",
                        "command": "clang -I/tmp/vibeos/dll/win32/widget -isystem "
                        "/tmp/vibeos/sdk/lib/atl -isystem/tmp/vibeos/sdk/include "
                        f"-c /tmp/vibeos/dll/win32/widget/{stem}.c",
                    }
                    for stem in ("main", "helper")
                ]
            )
        )
        module = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
        db = load_compile_db(root, module, "i386")
        assert db is not None
        incs = [str(p) for p in db.include_dirs]
        assert any(p.endswith("sdk/lib/atl") for p in incs), incs
        assert any(p.endswith("sdk/include") for p in incs), incs

    def test_a_dir_the_generator_already_passes_is_not_re_emitted(self, tmp_path: Path):
        root = _basic_module(tmp_path)
        self._db(tmp_path, ["dll/win32/widget", "sdk/include", "sdk/include/psdk"])
        dp = derive(_mod(tmp_path), root)
        both = dp.extra_inc + dp.late_inc
        assert not any(e.endswith('/sdk/include"') for e in both), both
        assert not any("sdk/include/psdk" in e for e in both), both

    def test_the_build_dir_sdk_includes_never_bake_an_arch(self, tmp_path: Path):
        """`${BUILD_DIR}/sdk/...` is per-arch in the generator. Emitting the observed
        `build-i386/sdk/...` would grade all three arches against i386's generated
        headers — the cross-arch leak AGENTS.md forbids."""
        root = _basic_module(tmp_path)
        (root / "build-i386/sdk/include/reactos/mc").mkdir(parents=True, exist_ok=True)
        self._db(
            tmp_path,
            ["dll/win32/widget", "sdk/include", "build-i386/sdk/include/reactos/mc"],
        )
        dp = derive(_mod(tmp_path), root)
        both = dp.extra_inc + dp.late_inc
        assert not any("build-i386/sdk/" in e for e in both), both


# ---------------------------------------------------------------------------
# The wrapper must mirror what the TU ACTUALLY compiles with
# ---------------------------------------------------------------------------


class TestPrologueFidelity:
    def test_a_config_h_undef_kills_the_guarded_include(self, tmp_path: Path):
        """`#ifdef HAVE_LDAP_H / #include <ldap.h> / #endif` used to drop the guard and
        KEEP the include, promoting a conditional include to an unconditional one.
        ReactOS does not vendor OpenLDAP, so bindgen then died on a missing header."""
        undefs = frozenset({"HAVE_LDAP_H"})
        src = (
            '#include "config.h"\n'
            "#ifdef HAVE_LDAP_H\n"
            "#include <ldap.h>\n"
            "#endif\n"
            '#include "windef.h"\n'
            "int f(void) { return 0; }\n"
        )
        lines, conditional = scan_preamble(src, undefs)
        assert "#include <ldap.h>" not in lines
        assert lines == ['#include "config.h"', '#include "windef.h"']
        assert not conditional  # decided, so nothing for the caller to review

    def test_the_live_arm_of_a_decided_guard_is_kept(self, tmp_path: Path):
        undefs = frozenset({"HAVE_LDAP_H"})
        src = '#ifdef HAVE_LDAP_H\n#include <ldap.h>\n#else\n#include "fallback.h"\n#endif\n'
        lines, _ = scan_preamble(src, undefs)
        assert lines == ['#include "fallback.h"']

    def test_a_merged_prologue_keeps_each_tus_own_order(self, tmp_path: Path):
        merged: list[str] = []
        merge_prologue(merged, ['#include "config.h"', '#include "gdi_private.h"'])
        merge_prologue(merged, ['#include "config.h"', '#include "wine/port.h"'])
        assert merged == [
            '#include "config.h"',
            '#include "wine/port.h"',
            '#include "gdi_private.h"',
        ]

    def test_a_merged_define_lands_before_the_header_it_configures(self, tmp_path: Path):
        """crypt32: base64.c put wincrypt.h first; oid.c defines the extra-fields switch
        before it. The define must precede wincrypt.h, not trail oid.c's previous line."""
        merged: list[str] = []
        merge_prologue(merged, ["#include <windef.h>", "#include <wincrypt.h>"])
        merge_prologue(
            merged,
            [
                "#include <windef.h>",
                "#include <winternl.h>",
                "#define CRYPT_OID_INFO_HAS_EXTRA_FIELDS",
                '#include "wincrypt.h"',  # the other spelling of the same header
            ],
        )
        assert merged.index("#define CRYPT_OID_INFO_HAS_EXTRA_FIELDS") < merged.index(
            "#include <wincrypt.h>"
        )
        assert merged.index("#include <windef.h>") < merged.index(
            "#define CRYPT_OID_INFO_HAS_EXTRA_FIELDS"
        )

    def test_a_late_tu_cannot_respell_a_header_ahead_of_its_define(self, tmp_path: Path):
        merged: list[str] = []
        merge_prologue(merged, ["#define CRYPT_OID_INFO_HAS_EXTRA_FIELDS", '#include "wincrypt.h"'])
        merge_prologue(merged, ["#include <windef.h>", "#include <wincrypt.h>"])
        assert merged == [
            "#include <windef.h>",
            "#define CRYPT_OID_INFO_HAS_EXTRA_FIELDS",
            '#include "wincrypt.h"',
        ]

    def test_a_reactos_guard_drops_the_wine_arm(self, tmp_path: Path):
        """user32_vista's win.c keeps wine's user_private.h under `#else` of
        `#ifdef __REACTOS__`; that header does not exist here."""
        src = (
            '#ifdef __REACTOS__\n#include "user32_vista.h"\n#else\n'
            '#include "user_private.h"\n#endif\n#ifndef __REACTOS__\n#include "dbt.h"\n#endif\n'
        )
        lines, conditional = scan_preamble(src, frozenset())
        assert lines == ['#include "user32_vista.h"']
        assert not conditional

    def test_an_undecidable_guard_still_keeps_both_arms_and_warns(self, tmp_path: Path):
        src = "#ifdef SOME_UNKNOWN\n#include <a.h>\n#else\n#include <b.h>\n#endif\n"
        lines, conditional = scan_preamble(src, frozenset())
        assert lines == ["#include <a.h>", "#include <b.h>"]
        assert conditional

    def test_a_pch_skipped_tu_does_not_get_the_pch_in_its_wrapper(self, tmp_path: Path):
        """wldap32's ber.c is add_pch()'s SKIP argument precisely because precomp.h's
        headers conflict with its own — injecting it recreates the conflict."""
        cmake = (
            "list(APPEND SOURCE main.c helper.c)\n"
            "list(APPEND PCH_SKIP_SOURCE helper.c)\n"
            "add_library(widget MODULE ${SOURCE} ${PCH_SKIP_SOURCE})\n"
            "set_module_type(widget win32dll)\n"
            'add_pch(widget precomp.h "${PCH_SKIP_SOURCE}")\n'
        )
        root = _basic_module(tmp_path, cmake=cmake)
        dp = derive(_mod(tmp_path), root)
        assert (_mod(tmp_path) / "helper.c").resolve() in dp.module.pch_skip
        assert (_mod(tmp_path) / "main.c").resolve() not in dp.module.pch_skip


class TestMostlyDeadBodies:
    """A pre-PAYMENT check, and it exists because skipping it cost real money.

    wldap32 looks like an 8,625-line LDAP client. In this tree every entry point
    compiles to `return WLDAP32_LDAP_NOT_SUPPORTED;` — 181 `#ifdef HAVE_LDAP` blocks
    across 19 of its 20 TUs are disabled because ReactOS does not vendor OpenLDAP.
    Translating it bought 162 functions of the path the compiler throws away.
    """

    def _tree_with_config(self, tmp_path: Path, body: str):
        root = _tree(tmp_path)
        (root / "sdk/include/wine").mkdir(parents=True, exist_ok=True)
        (root / "sdk/include/wine/config.h").write_text("/* #undef HAVE_LDAP */\n")
        mod = _mod(tmp_path)
        _write(mod / "CMakeLists.txt", CMAKE_USERMODE)
        _write(mod / "precomp.h", "typedef struct _WPRIV { int y; } WPRIV;\n")
        _write(mod / "main.c", '#include "precomp.h"\n' + body)
        _write(mod / "helper.c", '#include "precomp.h"\nint helper(void) { return 0; }\n')
        from rustconv.profile_derive import _wine_config_undefs

        _wine_config_undefs.cache_clear()
        return root

    def test_a_module_that_is_mostly_a_disabled_ifdef_is_flagged(self, tmp_path: Path):
        dead = "\n".join(f"    int x{i} = {i};" for i in range(60))
        body = (
            f"int go(void) {{\n    int ret = 0;\n#ifdef HAVE_LDAP\n{dead}\n#endif\n"
            "    return ret;\n}}\n"
        )
        root = self._tree_with_config(tmp_path, body)
        dp = derive(_mod(tmp_path), root)
        hits = [f for f in dp.findings if f.code == "MOSTLY_DEAD_BODIES"]
        assert hits, [f.code for f in dp.findings]
        assert "HAVE_LDAP" in hits[0].detail

    def test_an_ordinary_module_is_not_flagged(self, tmp_path: Path):
        live = "\n".join(f"    int x{i} = {i};" for i in range(60))
        body = f"int go(void) {{\n{live}\n    return 0;\n}}\n"
        root = self._tree_with_config(tmp_path, body)
        dp = derive(_mod(tmp_path), root)
        assert not [f for f in dp.findings if f.code == "MOSTLY_DEAD_BODIES"]

    def test_the_LIVE_arm_of_an_ifndef_is_not_counted_dead(self, tmp_path: Path):
        """`#ifndef HAVE_LDAP` over an undefined macro is the arm that IS compiled."""
        live = "\n".join(f"    int x{i} = {i};" for i in range(60))
        body = f"int go(void) {{\n#ifndef HAVE_LDAP\n{live}\n#endif\n    return 0;\n}}\n"
        root = self._tree_with_config(tmp_path, body)
        dp = derive(_mod(tmp_path), root)
        assert not [f for f in dp.findings if f.code == "MOSTLY_DEAD_BODIES"]


class TestIntegerGatedDeadCode:
    """The OTHER decidable gate: a module that pins a macro to a value with `-D`.

    wine's `/* #undef HAVE_LDAP */` was the only class the audit knew, so msvcrt sailed
    straight through it. msvcrt compiles with `-D_MSVCR_VER=0`, and concurrency.c puts all
    3,839 of its lines inside `#if _MSVCR_VER >= 100` while handler4.c puts 775 inside
    `defined(__x86_64__) && _MSVCR_VER>=140`. Both build to a 396-byte object with ZERO
    defined symbols, and both looked like prime translation targets.

    They are also why the finding is PER-TU: together they are 10.6% of msvcrt's compiled
    lines, under the 15% module-wide threshold, so the module-wide warning alone stayed
    silent on 4,614 lines of guaranteed-dead code.
    """

    def _tree_with_pinned_ver(self, tmp_path: Path, body: str, *, value: str = "0"):
        root = _tree(tmp_path)
        (root / "sdk/include/wine").mkdir(parents=True, exist_ok=True)
        (root / "sdk/include/wine/config.h").write_text("/* #undef HAVE_LDAP */\n")
        mod = _mod(tmp_path)
        _write(
            mod / "CMakeLists.txt",
            CMAKE_USERMODE + f"target_compile_definitions(widget PRIVATE _MSVCR_VER={value})\n",
        )
        _write(mod / "precomp.h", "typedef struct _WPRIV { int y; } WPRIV;\n")
        _write(mod / "main.c", '#include "precomp.h"\n' + body)
        _write(mod / "helper.c", '#include "precomp.h"\nint helper(void) { return 0; }\n')
        from rustconv.profile_derive import _wine_config_undefs

        _wine_config_undefs.cache_clear()
        return root

    def _dead_tu(self, tmp_path: Path, body: str, **kw):
        root = self._tree_with_pinned_ver(tmp_path, body, **kw)
        dp = derive(_mod(tmp_path), root)
        return [f for f in dp.findings if f.code == "DEAD_TU"]

    def test_a_wholly_version_gated_tu_is_flagged(self, tmp_path: Path):
        """concurrency.c's shape: the entire file inside one `#if _MSVCR_VER >= 100`."""
        dead = "\n".join(f"int fn{i}(void) {{ return {i}; }}" for i in range(60))
        hits = self._dead_tu(tmp_path, f"#if _MSVCR_VER >= 100\n{dead}\n#endif\n")
        assert hits, "a 100%-dead TU must be reported"
        assert "main.c" in hits[0].detail
        assert hits[0].severity == "error", "it is BLOCKING — it is about to cost money"

    def test_one_false_conjunct_kills_the_block_despite_an_unknown_neighbour(self, tmp_path: Path):
        """handler4.c's shape. We never learn whether `__x86_64__` is defined, and short
        circuit means we do not need to: `_MSVCR_VER>=140` is false on every arch."""
        dead = "\n".join(f"int fn{i}(void) {{ return {i}; }}" for i in range(60))
        hits = self._dead_tu(
            tmp_path, f"#if defined(__x86_64__) && _MSVCR_VER>=140\n{dead}\n#endif\n"
        )
        assert hits, "a decidably-false conjunct settles the whole `&&`"

    def test_a_satisfied_gate_is_not_flagged(self, tmp_path: Path):
        """The mirror image, and the one that would hurt: reporting LIVE code as dead
        sends someone to delete a body the compiler really is building."""
        live = "\n".join(f"int fn{i}(void) {{ return {i}; }}" for i in range(60))
        assert not self._dead_tu(tmp_path, f"#if _MSVCR_VER == 0\n{live}\n#endif\n")

    def test_the_else_arm_of_a_false_gate_is_live(self, tmp_path: Path):
        live = "\n".join(f"int fn{i}(void) {{ return {i}; }}" for i in range(60))
        body = f"#if _MSVCR_VER >= 100\nint dead_one(void);\n#else\n{live}\n#endif\n"
        assert not self._dead_tu(tmp_path, body)

    def test_an_unpinned_macro_decides_nothing(self, tmp_path: Path):
        """No `-D` for it, so its value is unknown and the block must stay UNKNOWN --
        never assumed dead."""
        code = "\n".join(f"int fn{i}(void) {{ return {i}; }}" for i in range(60))
        assert not self._dead_tu(tmp_path, f"#if _SOME_OTHER_VER >= 100\n{code}\n#endif\n")


class TestIntGuardEvaluator:
    """Unit-level truth table for `_eval_int_guard`. None means UNDECIDABLE, and the
    distinction from False is the whole safety property: False deletes code."""

    @staticmethod
    def _ev(expr: str, **pinned):
        from rustconv.profile_derive import _eval_int_guard

        return _eval_int_guard(expr, pinned)

    @pytest.mark.parametrize(
        "expr,expected",
        [
            ("_MSVCR_VER >= 100", False),
            ("_MSVCR_VER == 0", True),
            ("_MSVCR_VER != 0", False),
            ("_MSVCR_VER < 100", True),
            ("_MSVCR_VER > 100", False),
            ("_MSVCR_VER <= 0", True),
            ("(_MSVCR_VER >= 100)", False),
            ("_MSVCR_VER>=100", False),
        ],
    )
    def test_single_comparisons(self, expr, expected):
        assert self._ev(expr, _MSVCR_VER=0) is expected

    def test_hex_and_suffixed_literals(self):
        assert self._ev("_WIN32_WINNT >= 0x0601", _WIN32_WINNT=0x502) is False
        assert self._ev("_MSVCR_VER >= 100L", _MSVCR_VER=0) is False

    def test_and_chain_needs_every_conjunct_true(self):
        assert self._ev("_MSVCR_VER>=70 && _MSVCR_VER<=71", _MSVCR_VER=0) is False
        assert self._ev("_MSVCR_VER>=0 && _MSVCR_VER<=71", _MSVCR_VER=0) is True

    def test_or_chain_needs_one_true(self):
        assert self._ev("_MSVCR_VER>=140 || _MSVCR_VER==0", _MSVCR_VER=0) is True
        assert self._ev("_MSVCR_VER>=140 || _MSVCR_VER==99", _MSVCR_VER=0) is False

    def test_an_or_with_an_unknown_term_is_undecidable_not_false(self):
        """`#if _MSVCR_VER>=140 || defined(__UCRTSUPPORT__)` -- except.c really has this."""
        assert self._ev("_MSVCR_VER>=140 || defined(__UCRTSUPPORT__)", _MSVCR_VER=0) is None

    def test_mixed_precedence_is_refused(self):
        """Getting C's `&&`/`||` precedence subtly wrong would mark live code dead, and no
        real gate needs it badly enough to take that risk."""
        assert self._ev("A>1 && B>1 || C>1", A=0, B=0, C=9) is None

    def test_an_unpinned_macro_is_unknown(self):
        assert self._ev("_MSVCR_VER >= 100", SOMETHING_ELSE=1) is None


# --- an already-flipped module must refuse, not report empty sections ----------------


class TestFlippedModule:
    """A cohab flip comments the real `.c` out and leaves `rust_*.c` compiled, so the TU list
    is not EMPTY — it is one shim with no switch statements in it. Every audit then printed an
    empty section that read as a pass. sysdm shipped that way while carrying the exact defect
    the case-label audit exists to catch."""

    def test_a_cohab_scaffolding_tu_is_not_a_translation_surface(self):
        for name in (
            "rust_varargs_shim.c",
            "rust_scanf_shim.c",
            "rust_strsafe_shim.c",
            "rust_cohab_fat.c",
            "rust_layout_assert.c",
            "rust_cohab_stub.cpp",
        ):
            assert is_shim_tu(Path("dll/cpl/sysdm") / name), name

    def test_a_real_tu_is_not_mistaken_for_scaffolding(self):
        for name in ("sysdm.c", "environment.c", "rustle.c", "trust.c", "rustle.cpp"):
            assert not is_shim_tu(Path("dll/cpl/sysdm") / name), name

    def test_a_commented_out_source_list_is_restored(self):
        text = (
            "# list(APPEND SOURCE\n"
            "#     advanced.c\n"
            "#     environment.c\n"
            "#     precomp.h)\n"
            "\n"
            "list(APPEND SOURCE\n"
            "    rust_varargs_shim.c\n"
            "    precomp.h)\n"
        )
        out, restored = uncomment_flipped_source_lists(text)
        assert restored == ["advanced.c", "environment.c", "precomp.h"]
        assert "#" not in out
        assert out.count("list(APPEND SOURCE") == 2

    def test_a_commented_out_NON_source_block_is_left_commented(self):
        """Somebody disabled `# set(FOO bar)` on purpose; resurrecting it is not our business."""
        text = "# set(WITH_DEBUG TRUE)\n# set(OPTIMIZE off)\nlist(APPEND SOURCE a.c)\n"
        out, restored = uncomment_flipped_source_lists(text)
        assert restored == [] and out == text.rstrip("\n")

    def test_an_unbalanced_commented_block_is_left_alone(self):
        """Prose that happens to open a paren must not swallow the rest of the file."""
        text = "# list(APPEND SOURCE\n#     advanced.c\n\nlist(APPEND SOURCE b.c)\n"
        _out, restored = uncomment_flipped_source_lists(text)
        assert restored == []

    def test_a_comment_that_merely_mentions_sources_is_not_a_list(self):
        text = "# these used to be here: advanced.c environment.c\nlist(APPEND SOURCE a.c)\n"
        _out, restored = uncomment_flipped_source_lists(text)
        assert restored == []

    def test_a_shim_only_module_refuses_instead_of_auditing_nothing(self, tmp_path):
        flipped = CMAKE_USERMODE.replace(
            "list(APPEND SOURCE\n    main.c\n    helper.c\n",
            "# list(APPEND SOURCE\n#     main.c\n#     helper.c)\n\nlist(APPEND SOURCE\n"
            "    rust_varargs_shim.c\n",
        )
        root = _basic_module(tmp_path, cmake=flipped)
        _write(_mod(tmp_path) / "rust_varargs_shim.c", "#include <stdarg.h>\nvoid shim(void) {}\n")
        with pytest.raises(ProfileDeriveError, match="ONLY cohab scaffolding"):
            derive(_mod(tmp_path), root, use_compile_db=False)

    def test_flipped_sources_restores_the_translation_surface_it_refused_on(self, tmp_path):
        """The point of refusing: the pre-flip surface is still IN the CMakeLists, so a flipped
        module can be re-audited without going to git. sysdm goes 1 TU / 0 switch constants →
        13 TUs / 77 this way."""
        flipped = CMAKE_USERMODE.replace(
            "list(APPEND SOURCE\n    main.c\n    helper.c\n",
            "# list(APPEND SOURCE\n#     main.c\n#     helper.c)\n\nlist(APPEND SOURCE\n"
            "    rust_varargs_shim.c\n",
        )
        root = _basic_module(tmp_path, cmake=flipped)
        _write(_mod(tmp_path) / "rust_varargs_shim.c", "#include <stdarg.h>\nvoid shim(void) {}\n")
        dp = derive(_mod(tmp_path), root, use_compile_db=False, flipped_sources=True)
        assert {p.name for p in dp.module.compiled_tus} >= {"main.c", "helper.c"}
        assert {s.ident for s in dp.switch_consts} == {"WIDGET_MODE_FAST", "WIDGET_MODE_SLOW"}
        # And it says so, because the audit now describes C the build does not compile.
        assert any(f.code == "FLIPPED_SOURCES_RESTORED" for f in dp.module.findings)


class TestBlocklistFuncsEvidence:
    """The measurement REPORTS. It does not recommend, and the calibration is why."""

    def test_the_survey_separates_declared_prototypes_from_undeclared_calls(self, tmp_path):
        root = _basic_module(
            tmp_path,
            main_extra=(
                "int use(void)\n{\n"
                "    WidgetOpen(0);\n"  # declared by a closure header -> a prototype
                "    SamrConnect(0);\n"  # declared nowhere the closure walked
                "    return helper();\n"  # defined in this module -> not external
                "}\n"
            ),
        )
        _write(
            tmp_path / "sdk/include/psdk/widget_base.h",
            "#ifndef _WIDGET_BASE_H\n#define _WIDGET_BASE_H\n"
            "typedef struct _WBASE { int x; } WBASE;\n#define WIDGET_BASE_OK 1\n"
            "int WidgetOpen(int);\n#endif\n",
        )
        dp = derive(_mod(tmp_path), root, use_compile_db=False)
        assert dp.prototype_survey is not None
        assert "WidgetOpen" in dp.prototype_survey.prototypes
        assert "SamrConnect" in dp.prototype_survey.undeclared
        assert "helper" not in dp.prototype_survey.prototypes

    def test_the_crt_and_the_macro_vocabulary_are_not_a_hand_writing_burden(self, tmp_path):
        """A Rust crate gets `wcslen` from its own substrate and `ARRAYSIZE` expands inline.
        Leaving them in moved tcpsvcs a whole band (66 -> ~44)."""
        root = _basic_module(
            tmp_path,
            main_extra="int use(void) { return wcslen(0) + ARRAYSIZE(0) + NT_SUCCESS(0); }\n",
        )
        dp = derive(_mod(tmp_path), root, use_compile_db=False)
        both = set(dp.prototype_survey.prototypes) | set(dp.prototype_survey.undeclared)
        assert both.isdisjoint({"wcslen", "ARRAYSIZE", "NT_SUCCESS"})

    def test_the_survey_never_picks_the_flag(self, tmp_path):
        """samlib measures 60 declared prototypes and chose 0; tcpsvcs measures 47 and kept 1.
        A 13-unit gap on ten samples, whose boundary pair is exactly the pair whose reasoning
        was never about the count — so there is deliberately no recommendation field."""
        root = _basic_module(tmp_path)
        dp = derive(_mod(tmp_path), root, use_compile_db=False)
        assert not hasattr(dp.prototype_survey, "recommendation")
        assert "does NOT settle BLOCKLIST_FUNCS" in dp.prototype_survey.summary
        # And the emitted profile still says 1, with the measurement beside it, never in it.
        profile = emit_profile(dp)
        assert "    BLOCKLIST_FUNCS=1" in profile
        assert "BLOCKLIST_FUNCS=0" not in profile
        assert "# BLOCKLIST_FUNCS, MEASURED:" in profile


# ---------------------------------------------------------------------------
# A per-file ERROR must not block the whole module
# ---------------------------------------------------------------------------
#
# `derive_source` is MODULE-scoped, so every finding it produces reaches the
# caller no matter which .c is being translated. A DEAD_TU finding says "do not
# pay to translate THIS TU" about one specific file — but the translate gate
# blocked on `derived.errors` wholesale, so msvcrt's two permanently-dead TUs
# (handler4.c at 97%, concurrency.c at 98%) made EVERY other file in msvcrt
# unpayable, with no waiver flag anywhere. Both findings are correct; blocking
# the wrong files on them was not.


def _result_with(findings):
    """A minimal stand-in carrying just the finding-partition API under test."""

    class _R:
        def __init__(self, fs):
            self.findings = list(fs)

        errors = DerivedProfile.errors
        blocking_errors = DerivedProfile.blocking_errors
        deferred_errors = DerivedProfile.deferred_errors

    return _R(findings)


def test_per_file_error_blocks_only_its_own_file():
    dead = Finding("error", "DEAD_TU", "concurrency.c is 98% dead", subject="msvcrt/concurrency.c")
    res = _result_with([dead])

    # Translating the dead TU itself: still blocked. This is the half that must
    # never regress — it is the finding doing its actual job.
    assert res.blocking_errors("msvcrt/concurrency.c") == [dead]
    assert res.deferred_errors("msvcrt/concurrency.c") == []

    # Translating a different TU in the same module: not blocked...
    assert res.blocking_errors("msvcrt/console.c") == []
    # ...but still REPORTED. A finding that stops blocking must not also stop
    # being visible, or the module quietly loses the warning entirely.
    assert res.deferred_errors("msvcrt/console.c") == [dead]


def test_module_wide_error_blocks_every_file():
    """`subject is None` is the module-wide case and keeps blocking everything."""
    wide = Finding("error", "SWITCH_CONST_IN_BASE_HEADER", "_PC_24 is not in the island")
    res = _result_with([wide])
    for target in ("msvcrt/console.c", "msvcrt/concurrency.c", "msvcrt/math.c"):
        assert res.blocking_errors(target) == [wide]
        assert res.deferred_errors(target) == []


def test_no_file_argument_keeps_whole_module_meaning():
    """A bare report (no file selected) still sees every error."""
    dead = Finding("error", "DEAD_TU", "x", subject="m/a.c")
    wide = Finding("error", "OTHER", "y")
    res = _result_with([dead, wide])
    assert res.blocking_errors() == [dead, wide]


def test_resolve_sys_crate_strips_every_target_role_suffix(tmp_path: Path) -> None:
    """A CMake TARGET carries a role suffix the -sys crate does not.

    msvcrt's `.c` are split across `msvcrt_shared` and `msvcrt_static`, and BOTH import
    `msvcrt-sys`. Resolving to `ntdll-sys` instead makes every constant look absent, and
    those findings are BLOCKING (§9.112) — so the gate that exists to catch silent
    catch-all `match` arms becomes one that cannot be satisfied. The first fix here
    special-cased `_static` only, which left `--target msvcrt_shared` still emitting six
    blocking findings for constants that were present in `msvcrt-sys` and correct.
    A partial fix was indistinguishable from no fix, so pin every shape.
    """
    rust = tmp_path / "sdk/lib/rust"
    for crate in ("msvcrt-sys", "ntdll-sys", "ntkrnl-sys"):
        (rust / crate / "src").mkdir(parents=True)

    for target in ("msvcrt", "msvcrt_shared", "msvcrt_static", "msvcrt_a_b_c"):
        assert resolve_sys_crate(tmp_path, target, usermode=True) == "msvcrt-sys", target

    # A path, not just a bare name.
    assert resolve_sys_crate(tmp_path, "dll/win32/msvcrt", usermode=True) == "msvcrt-sys"

    # No own island -> the mode default, and the suffix walk must not invent a crate.
    assert resolve_sys_crate(tmp_path, "shell32_static", usermode=True) == "ntdll-sys"
    assert resolve_sys_crate(tmp_path, "portcls", usermode=False) == "ntkrnl-sys"


class TestCargoKernelTarget:
    """ntoskrnl links through `add_cargo_module(... KIND kernelexe)` and flips per entry."""

    def _tree(self, tmp_path):
        root = tmp_path
        (root / "ntoskrnl/ps").mkdir(parents=True)
        (root / "ntoskrnl/ps/job.c").write_text("int PspJob(void) { return 0; }\n")
        (root / "sdk/lib/cmlib").mkdir(parents=True)
        (root / "sdk/lib/cmlib/cmlib.h").write_text("/* */\n")
        (root / "sdk/lib/cmlib/CMakeLists.txt").write_text(
            "add_library(cmlib x.c)\n"
            "target_include_directories(cmlib INTERFACE ${CMAKE_CURRENT_SOURCE_DIR})\n"
        )
        (root / "ntoskrnl/ntos.cmake").write_text(
            "list(APPEND SOURCE\n"
            "    # ps/ — replaced by Rust\n"
            "    #${REACTOS_SOURCE_DIR}/ntoskrnl/ps/job.c\n"
            "    #${REACTOS_SOURCE_DIR}/ntoskrnl/ps/gone.c\n"
            "    )\n"
        )
        (root / "ntoskrnl/CMakeLists.txt").write_text(
            "include(ntos.cmake)\n"
            "add_cargo_module(ntoskrnl ntoskrnl-cargo ntoskrnl.exe\n"
            "    KIND kernelexe\n"
            "    EXTRA_DEPENDS cmlib rtl)\n"
        )
        return root

    def test_repo_rooted_flipped_entry_is_restored_only_if_on_disk(self, tmp_path):
        root = self._tree(tmp_path)
        text = (root / "ntoskrnl/ntos.cmake").read_text()
        _out, restored = uncomment_flipped_source_lists(text, root / "ntoskrnl", root)
        assert restored == ["${REACTOS_SOURCE_DIR}/ntoskrnl/ps/job.c"]

    def test_arch_genex_flipped_entry_is_restored_for_its_arch_only(self, tmp_path):
        root = self._tree(tmp_path)
        text = (
            "list(APPEND SOURCE\n"
            "    #$<$<STREQUAL:${ARCH},i386>:${REACTOS_SOURCE_DIR}/ntoskrnl/ps/job.c>\n"
            "    )\n"
        )
        out, restored = uncomment_flipped_source_lists(text, root / "ntoskrnl", root, "i386")
        assert restored == ["${REACTOS_SOURCE_DIR}/ntoskrnl/ps/job.c"]
        assert "    ${REACTOS_SOURCE_DIR}/ntoskrnl/ps/job.c" in out.splitlines()
        _out, restored = uncomment_flipped_source_lists(text, root / "ntoskrnl", root, "amd64")
        assert restored == []

    def test_kernelexe_is_a_kernel_target_with_linked_interface_includes(self, tmp_path):
        root = self._tree(tmp_path)
        _interface_include_index.cache_clear()
        m = parse_cmakelists(
            root / "ntoskrnl/CMakeLists.txt", root, arch="amd64", flipped_sources=True
        )
        assert m.name == "ntoskrnl" and m.module_type == "kernel"
        assert [p.name for p in m.compiled_tus] == ["job.c"]
        assert (root / "sdk/lib/cmlib") in m.include_dirs


def test_a_backslash_include_resolves_like_the_compiler_does(tmp_path):
    """win32ss/gdi/dib/dib_new.c writes `#include "..\\diblib\\DibLib_interface.h"`."""
    from rustconv.profile_derive import Include, IncludeEnv, resolve_include

    (tmp_path / "dib").mkdir()
    (tmp_path / "diblib").mkdir()
    header = tmp_path / "diblib" / "DibLib_interface.h"
    header.write_text("/* */\n")
    inc = Include(
        spelling='"..\\\\diblib\\\\DibLib_interface.h"',
        name="..\\diblib\\DibLib_interface.h",
        angled=False,
        line=11,
    )
    env = IncludeEnv(repo_root=tmp_path, arch="amd64", module_dir=tmp_path, build_dir=None)
    assert resolve_include(inc, tmp_path / "dib" / "dib_new.c", env) == header.resolve()


def test_a_header_reached_only_conditionally_makes_its_includes_conditional(tmp_path):
    """dbghelp: compat.h (the host build's arm) includes typedefs.h unconditionally, but the
    DLL reaches compat.h only in the `#else` of `#ifndef DBGHELP_STATIC_LIB`."""
    from rustconv.profile_derive import IncludeEnv, walk_includes

    (tmp_path / "priv.h").write_text(
        '#pragma once\n#ifndef DBGHELP_STATIC_LIB\n#include "real.h"\n#else\n'
        '#include "compat.h"\n#endif\n'
    )
    (tmp_path / "real.h").write_text("/* */\n")
    (tmp_path / "compat.h").write_text("#pragma once\n#include <typedefs.h>\n")
    tu = tmp_path / "a.c"
    tu.write_text('#include "priv.h"\n')
    env = IncludeEnv(repo_root=tmp_path, arch="amd64", module_dir=tmp_path, build_dir=None)
    (u,) = [u for u in walk_includes([tu], env).unresolved if u.name == "typedefs.h"]
    assert u.conditional
    # An unconditional path to the same header later makes its includes hard again.
    (tmp_path / "b.c").write_text('#include "priv.h"\n#include "compat.h"\n')
    (u,) = [u for u in walk_includes([tmp_path / "b.c"], env).unresolved if u.name == "typedefs.h"]
    assert not u.conditional


def test_a_packing_push_in_a_prologue_never_reaches_the_wrapper():
    # partlist.c: its prologue ends in `#include <pshpack1.h>`; the matching poppack comes after
    # two typedefs. Mirrored into setuplib's merged wrapper it packed every later header.
    src = (
        '#include "precomp.h"\n#include "registry.h"\n#include <pshpack1.h>\n'
        "typedef struct _X { char a; int b; } X;\n#include <poppack.h>\n"
    )
    lines, _ = scan_preamble(src)
    assert lines == ['#include "precomp.h"', '#include "registry.h"']


def test_dummyunionname1_is_an_anonymous_member_not_a_type(tmp_path):
    from rustconv.profile_derive import header_type_defs

    h = tmp_path / "cryptuiapi.h"
    h.write_text("typedef struct _S {\n    union {\n        int a;\n    } DUMMYUNIONNAME1;\n} S;\n")
    # inetcpl was split into two islands over this name alone.
    assert header_type_defs(h) == {"_S", "S"}


def test_one_line_enum_members_are_owned(tmp_path):
    """extrac32: `enum {OUTSIDE_ARG, INSIDE_ARG, INSIDE_QUOTED_ARG} state;` inside a function."""
    from rustconv.profile_derive import header_symbols

    c = tmp_path / "x.c"
    c.write_text(
        "void f(void)\n{\n    enum {OUTSIDE_ARG, INSIDE_ARG, INSIDE_QUOTED_ARG} state;\n}\n"
    )
    got = header_symbols(c, frozenset({"INSIDE_ARG", "INSIDE_QUOTED_ARG", "NOPE"}))
    assert set(got) == {"INSIDE_ARG", "INSIDE_QUOTED_ARG"}


def test_a_shared_definition_guard_is_not_a_conflict(tmp_path):
    """dxdiag: d3d9types.h and dsound.h both define _D3DVECTOR inside #ifndef D3DVECTOR_DEFINED."""
    from rustconv.profile_derive import definition_guards

    body = "#ifndef D3DVECTOR_DEFINED\ntypedef struct _D3DVECTOR {\n float x;\n} D3DVECTOR;\n#define D3DVECTOR_DEFINED\n#endif\n"
    a = tmp_path / "a.h"
    a.write_text(body)
    b = tmp_path / "b.h"
    b.write_text("/* other */\n" + body)
    c = tmp_path / "c.h"
    c.write_text("typedef struct _D3DVECTOR { int y; } D3DVECTOR;\n")
    assert definition_guards(a, "_D3DVECTOR") & definition_guards(b, "_D3DVECTOR") == {
        "D3DVECTOR_DEFINED"
    }
    assert not definition_guards(c, "_D3DVECTOR")


def test_macro_kind_is_linear_on_an_unclosed_identifier_run():
    """sndvol32: a long `(IDENT | ...` with no `)` after the identifiers backtracked
    exponentially in the cast-stripping regex (16-33 minutes per TU)."""
    import time

    from rustconv.profile_derive import _macro_kind

    t = time.time()
    assert (
        _macro_kind("(MIXERCONTROL_CONTROLTYPE_BOOLEANMETER_WITH_A_LONG_NAME | 3") == "expression"
    )
    assert time.time() - t < 1
    assert _macro_kind("((unsigned long)(0x10) | (DWORD) 5)") == "literal"


def test_xmacro_enumerators_own_their_generated_members(tmp_path):
    from rustconv.profile_derive import xmacro_enumerators

    (tmp_path / "keys.h").write_text(
        "DEFINE_K(48, 0x09, K_TAB, VK_TAB, TRUE)\nDEFINE_K(50, 0x0D, K_ENTER, VK_RETURN, TRUE)\n"
    )
    (tmp_path / "kbd.c").write_text(
        "#define DEFINE_K(code, vk, name, vkname, special) \\\n    name = code,\n"
        'typedef enum {\n#include "keys.h"\n} KEY;\n#undef DEFINE_K\n'
        "#define DEFINE_K(code, vk, name, vkname, special) vk,\n"
        'static const int vks[] = {\n#include "keys.h"\n};\n'
    )
    got = xmacro_enumerators(tmp_path / "kbd.c", frozenset({"K_TAB", "K_ENTER", "VK_TAB"}))
    assert got == {"K_TAB": ("enum", "48"), "K_ENTER": ("enum", "50")}


def test_enum_members_after_the_first_on_a_line_are_owned(tmp_path):
    """cmd.h packs `C_MULTI, C_OR, C_AND, C_PIPE,` on one line: every member after the
    first was reported UNOWNED, a false §9.112 alarm that blocked the module."""
    from rustconv.profile_derive import header_symbols

    h = tmp_path / "cmd.h"
    h.write_text(
        "typedef enum _T\n{\n    C_COMMAND,\n    C_MULTI, C_OR, C_AND, C_PIPE,\n"
        "    C_FOR, C_IF, C_REM\n} T;\n"
    )
    wanted = frozenset({"C_MULTI", "C_OR", "C_PIPE", "C_IF", "C_REM"})
    assert set(header_symbols(h, wanted)) == wanted


def test_a_prologue_arm_only_another_target_compiles_is_dropped(tmp_path):
    """apphelp's sdbwrite.c: `#if !defined(SDBWRITE_HOSTTOOL)` ... `#else #include
    <typedefs.h>`, the host tool's arm, which only xml2sdb's CMakeLists defines. Mirrored
    into the wrapper it asked bindgen for a header no target include path has."""
    import subprocess

    from rustconv.profile_derive import _foreign_build_flags, scan_preamble

    (tmp_path / "tool").mkdir()
    (tmp_path / "tool" / "CMakeLists.txt").write_text("add_definitions(-DHOSTTOOL=1)\n")
    tu = tmp_path / "write.c"
    tu.write_text(
        '#if !defined(HOSTTOOL)\n#include "windef.h"\n#else\n#include <typedefs.h>\n#endif\n'
        '#ifdef _WIN64\n#include "wide.h"\n#endif\nint x;\n'
    )
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    subprocess.run(["git", "-C", str(tmp_path), "add", "-A"], check=True)
    undefined = _foreign_build_flags([tu], tmp_path, set())
    # _WIN64 is the compiler's, never a CMake flag: undecided, so both arms stay.
    assert undefined == {"HOSTTOOL"}
    keep, _ = scan_preamble(tu.read_text(), undefined)
    assert '#include "windef.h"' in keep and "#include <typedefs.h>" not in keep
    assert '#include "wide.h"' in keep
    # A module that defines it itself keeps the host arm decidable the other way round.
    assert _foreign_build_flags([tu], tmp_path, {"-DHOSTTOOL=1"}) == frozenset()


def test_a_sizeof_case_label_is_a_number_not_an_arm(tmp_path):
    """videoprt's `case sizeof(VIDEO_HW_INITIALIZATION_DATA):` -- the operand is a type, and
    a size can never become a name pattern that binds everything. The SIZE_OF_* macro arms
    beside it are still audited."""
    root = _basic_module(tmp_path)
    _write(
        _mod(tmp_path) / "helper.c",
        '#include "precomp.h"\n'
        "int s(unsigned n){ switch (n) {\n"
        "    case SIZE_OF_NT4_DATA: return 1;\n"
        "    case sizeof(VIDEO_HW_INITIALIZATION_DATA): return 2;\n"
        "    case sizeof(struct S) + EXTRA: return 3;\n"
        "    default: return 0;\n} }\n",
    )
    idents = {c.ident for c in find_switch_constants([_mod(tmp_path) / "helper.c"], root)}
    assert idents == {"SIZE_OF_NT4_DATA", "EXTRA"}


def test_ntddi_follows_a_win32_winnt_outside_the_table():
    """A module compiled at 0x0A00 (the Wine 11.19 imports) gets the matching NTDDI_VERSION,
    not the 0x502 fallback that trips sdkddkver.h's mismatch #error in its island."""
    from rustconv.profile_derive import _ntddi_for

    assert _ntddi_for("0x0A00") == "0x0A000000"
    assert _ntddi_for("0x502") == "0x05020400"  # the table's service-pack choice still wins
    assert _ntddi_for("0x603") == "0x06030000"


def test_a_tu_that_flips_the_charset_is_an_instantiation_not_the_island():
    """fc: texta.c `#undef UNICODE`s to instantiate text.h as ANSI while textw.c keeps the
    module's UNICODE. Merged into the wrapper, texta.c's toggles made the whole island ANSI
    and conutils.h `#error`ed. A module whose TUs all agree keeps its toggles."""
    from rustconv.profile_derive import charset_instantiations

    texta = ["#undef UNICODE", "#undef _UNICODE", "#define _MBCS", '#include "text.h"']
    textw = ["#define UNICODE", "#define _UNICODE", "#undef _MBCS", '#include "text.h"']
    fc = ['#include "fc.h"']
    assert charset_instantiations([fc, texta, textw], True) == {1}
    # Every TU of an ANSI-declared module defines UNICODE: that is the module's charset.
    assert charset_instantiations([textw, textw], False) == set()
    assert charset_instantiations([texta, texta], True) == set()


def test_one_tu_retargeting_the_sdk_version_stays_out_of_the_island():
    """shlwapi: assoc.c alone redefines _WIN32_WINNT to VISTA; merged module-wide it
    contradicted -DNTDDI_VERSION and sdkddkver.h `#error`ed. A module whose TUs all
    re-target keeps the override."""
    from rustconv.profile_derive import version_overrides

    assoc = [
        "#undef _WIN32_WINNT",
        "#define _WIN32_WINNT _WIN32_WINNT_VISTA",
        "#include <windef.h>",
    ]
    path = ['#include "precomp.h"']
    assert version_overrides([path, assoc, path]) == {1}
    assert version_overrides([assoc, assoc]) == set()
    assert version_overrides([path, path]) == set()


def test_a_dotted_target_name_is_read_whole(tmp_path):
    from rustconv.profile_derive import _target_names

    (tmp_path / "CMakeLists.txt").write_text(
        "add_executable(rapps.com main.c rapps.rc)\nadd_library(lib_x STATIC a.c)\n"
    )
    assert _target_names(tmp_path / "CMakeLists.txt") == {"rapps.com", "lib_x"}


def test_a_cargo_linked_module_still_owns_its_flipped_sources(tmp_path):
    # cargo_cell_gen keeps no source list: the translated C survives only as a comment block,
    # and the flags moved to `<m>_shims`. `port replay` refused every cargo-linked module with
    # "no proven CMake source owner" until the parse read both.
    from rustconv.profile_derive import _target_names, parse_cmakelists

    mod = tmp_path / "base" / "wscript"
    mod.mkdir(parents=True)
    for name in ("host.c", "main.c", "rust_varargs_shim.c"):
        (mod / name).write_text("")
    (mod / "CMakeLists.txt").write_text(
        "# wscript.exe is all Rust (wscript-rust) and cargo links it:\n"
        "# The translated C, kept on disk:\n"
        "# host.c  # replaced by Rust (sdk/lib/rust/wscript-rust/src/wscript/host.rs)\n"
        "# main.c  # replaced by Rust (sdk/lib/rust/wscript-rust/src/wscript/main.rs)\n"
        "add_library(wscript_shims OBJECT rust_varargs_shim.c)\n"
        "target_compile_definitions(wscript_shims PRIVATE UNICODE _UNICODE)\n"
        "add_cargo_module(wscript wscript-cargo wscript.exe\n"
        "    KIND win32exe\n    BODY_CRATE wscript-rust)\n"
    )
    cml = mod / "CMakeLists.txt"
    assert "wscript" in _target_names(cml)
    live = parse_cmakelists(cml, tmp_path, arch="amd64", target="wscript")
    assert live.compiled_tus == []
    m = parse_cmakelists(cml, tmp_path, arch="amd64", target="wscript", flipped_sources=True)
    assert sorted(p.name for p in m.compiled_tus) == ["host.c", "main.c"]
    assert m.module_type == "win32cui" and m.unicode
    assert "-DUNICODE" in m.definitions


def test_a_cargo_module_flipped_before_cargo_cell_gen_owns_its_commented_list(tmp_path):
    # netcfgx (and ~46 others) were already flipped when cargo_cell_gen ran, so the "kept on
    # disk" block it wrote is empty -- here followed by a prose line that merely STARTS with a
    # file name -- and the real sources are the commented `list(APPEND SOURCE ...)`. translate
    # refused tcpipconf_notify.c with "no proven CMake source owner" until both were read.
    from rustconv.profile_derive import parse_cmakelists

    mod = tmp_path / "dll" / "netcfgx"
    mod.mkdir(parents=True)
    for name in ("netcfgx.c", "tcpipconf_notify.c", "rust_strsafe_shim.c"):
        (mod / name).write_text("")
    (mod / "CMakeLists.txt").write_text(
        "# list(APPEND SOURCE\n"
        "#     netcfgx.c\n"
        "#     tcpipconf_notify.c\n"
        "#     precomp.h)\n"
        "# The translated C, kept on disk:\n"
        "# rust_strsafe_shim.c is no longer built (retired 2026-09-25)\n"
        "add_cargo_module(netcfgx netcfgx-cargo netcfgx.dll\n"
        "    KIND win32dll\n    BODY_CRATE netcfgx-rust)\n"
    )
    m = parse_cmakelists(
        mod / "CMakeLists.txt", tmp_path, arch="amd64", target="netcfgx", flipped_sources=True
    )
    assert {"netcfgx.c", "tcpipconf_notify.c"} <= {p.name for p in m.compiled_tus}


def test_a_cargo_linked_kernel_driver_owns_its_commented_list(tmp_path):
    # storport links through `add_cargo_module(... KIND kernelmodedriver)`; re-deriving it for
    # an upstream re-port refused with "no add_library()/add_executable() found".
    from rustconv.profile_derive import parse_cmakelists

    mod = tmp_path / "drivers" / "storport"
    mod.mkdir(parents=True)
    for name in ("fdo.c", "srbex.c"):
        (mod / name).write_text("")
    (mod / "CMakeLists.txt").write_text(
        "list(APPEND SOURCE\n    #fdo.c\n    #srbex.c\n    )\n"
        "add_cargo_module(storport storport-cargo storport.sys\n"
        "    KIND kernelmodedriver\n    BODY_CRATE storport-rust)\n"
    )
    m = parse_cmakelists(
        mod / "CMakeLists.txt", tmp_path, arch="amd64", target="storport", flipped_sources=True
    )
    assert {"fdo.c", "srbex.c"} <= {p.name for p in m.compiled_tus}
    assert m.module_type == "kernelmodedriver" and not m.is_usermode


def test_late_includes_are_file_scope_and_live_only():
    """wscript's main.c includes <msxml2.h> at line 749 under `#ifdef __REACTOS__`; the
    prologue mirror stopped at the first code line, so the island had none of msxml2.h."""
    src = (
        "#include <windows.h>\n"
        "static int x;\n"
        "#ifdef __REACTOS__\n"
        "#include <msxml2.h>\n"
        "#endif\n"
        "#ifndef __REACTOS__\n"
        "#include <unistd.h>\n"
        "#endif\n"
        "#ifdef SOMETHING_UNKNOWN\n"
        "#include <maybe.h>\n"
        "#endif\n"
        "/* a comment\n"
        "#include <commented.h>\n"
        "*/\n"
        "void f(void)\n"
        "{\n"
        '    const char *s = "{";\n'
        '#include "body.inl"\n'
        "}\n"
        '#include "after.h"\n'
    )
    live, undecided = late_includes(src)
    assert live == [(4, "#include <msxml2.h>"), (20, '#include "after.h"')]
    assert undecided == [(10, "#include <maybe.h>")]


def test_a_defined_conjunction_settles_a_late_include_and_its_config_define():
    """schannel_mbedtls.c: its mbedTLS includes sit under
    `#if defined(SONAME_LIBMBEDTLS) && !defined(HAVE_SECURITY_SECURITY_H) && ...` (one
    config.h #define, two #undefs), after `#define MBEDTLS_ALLOW_PRIVATE_ACCESS`, which
    renames every private field the module reads. Both must reach the wrapper."""
    src = (
        '#include "config.h"\n'
        "int x;\n"
        "#if defined(SONAME_LIBMBEDTLS) && !defined(HAVE_SEC) && !defined SONAME_LIBGNUTLS\n"
        "#define MBEDTLS_ALLOW_PRIVATE_ACCESS\n"
        "#define HELPER(x) (x)\n"
        "#include <mbedtls/ssl.h>\n"
        "#endif\n"
        "#if defined(SONAME_LIBMBEDTLS) && defined(UNKNOWN_ONE)\n"
        "#include <maybe.h>\n"
        "#endif\n"
        "#if defined(SONAME_LIBMBEDTLS) && defined(HAVE_SEC)\n"
        "#include <dead.h>\n"
        "#endif\n"
        "#if defined(A) || defined(SONAME_LIBMBEDTLS)\n"
        "#include <or.h>\n"
        "#endif\n"
    )
    undef = frozenset({"HAVE_SEC", "SONAME_LIBGNUTLS"})
    defined = frozenset({"SONAME_LIBMBEDTLS", "__REACTOS__"})
    defines: list[tuple[int, str]] = []
    live, undecided = late_includes(src, undef, defined, defines)
    assert live == [(6, "#include <mbedtls/ssl.h>")]
    assert undecided == [(9, "#include <maybe.h>"), (15, "#include <or.h>")]
    assert defines == [(4, "#define MBEDTLS_ALLOW_PRIVATE_ACCESS"), (5, "#define HELPER(x) (x)")]


def test_a_cpp_cohab_stub_is_a_shim_not_a_translation_unit():
    """A flipped C++ app keeps rust_cohab_stub.cpp; rapps recorded it as a TU."""
    assert is_shim_tu(Path("base/applications/rapps/rust_cohab_stub.cpp"))
    assert is_shim_tu(Path("dll/win32/x/rust_varargs_shim.c"))
    assert not is_shim_tu(Path("base/applications/rapps/appview.cpp"))
    assert not is_shim_tu(Path("base/applications/rapps/rust_notes.h"))


def test_only_exported_macros_are_reexported(tmp_path):
    (tmp_path / "lib.rs").write_text(
        "#[macro_export]\nmacro_rules! ZeroMemory { () => {} }\n"
        "#[macro_export]\n#[doc(hidden)]\nmacro_rules! HIWORD { () => {} }\n"
        "pub fn f() {\n    macro_rules! at { () => {} }\n}\n"
    )
    from rustconv.profile_derive import exported_macro_names

    assert exported_macro_names(tmp_path) == ["HIWORD", "ZeroMemory"]


def test_a_guid_only_tu_is_recognised():
    guid_c = (
        "/* DO NOT USE THE PRECOMPILED HEADER FOR THIS FILE! */\n#define WIN32_NO_STATUS\n"
        "#include <windef.h>\n#include <dsound.h>\n#include <initguid.h>\n"
        "#include <dsdriver.h>\n\n/* NO CODE HERE */\n"
    )
    from rustconv import profile_derive

    assert profile_derive._guid_only_tu(guid_c)
    assert not profile_derive._guid_only_tu(guid_c + "int x;\n")
    assert not profile_derive._guid_only_tu("#include <windef.h>\n")


def test_a_body_less_cell_owns_its_shims_sources(tmp_path):
    # ddraw: made body-less (cargo replays ddraw_shims' compile) BEFORE translation. The
    # module target compiled "no in-tree .c" and derive pointed at --target ddraw_shims.
    from rustconv.profile_derive import parse_cmakelists

    mod = tmp_path / "dll" / "ddraw"
    mod.mkdir(parents=True)
    for name in ("ddraw.c", "main.c", "rust_cohab_stub.c"):
        (mod / name).write_text("")
    (mod / "CMakeLists.txt").write_text(
        "add_library(ddraw_shims OBJECT ddraw.c main.c rust_cohab_stub.c)\n"
        "target_compile_definitions(ddraw_shims PRIVATE UNICODE _UNICODE)\n"
        "add_cargo_module(ddraw ddraw-cargo ddraw.dll\n    KIND win32dll\n"
        "    DESTINATION reactos/system32)\n"
    )
    m = parse_cmakelists(mod / "CMakeLists.txt", tmp_path, arch="amd64", target="ddraw")
    assert sorted(p.name for p in m.compiled_tus) == ["ddraw.c", "main.c"]
    assert m.name == "ddraw" and m.module_type == "win32dll" and m.unicode


def test_a_shims_source_spelled_through_a_variable_resolves_repo_rooted(tmp_path):
    # d3d10: `add_library(d3d10_shims OBJECT ... ${REACTOS_SOURCE_DIR}/dll/.../blob.c)` kept
    # the entry raw, joined it under the module dir, and crashed reading a path that does
    # not exist. A bare `${SOURCE}` list name must still stay a list reference.
    from rustconv.profile_derive import parse_cmakelists

    mod = tmp_path / "dll" / "d3d10"
    mod.mkdir(parents=True)
    other = tmp_path / "dll" / "d3dcompiler_43"
    other.mkdir(parents=True)
    (mod / "main.c").write_text("")
    (mod / "listed.c").write_text("")
    (other / "blob.c").write_text("")
    (mod / "CMakeLists.txt").write_text(
        "list(APPEND SOURCE listed.c)\n"
        "add_library(d3d10_shims OBJECT main.c ${SOURCE}"
        " ${REACTOS_SOURCE_DIR}/dll/d3dcompiler_43/blob.c)\n"
        "add_cargo_module(d3d10 d3d10-cargo d3d10.dll\n    KIND win32dll\n"
        "    DESTINATION reactos/system32)\n"
    )
    m = parse_cmakelists(mod / "CMakeLists.txt", tmp_path, arch="amd64", target="d3d10")
    got = sorted(str(p.resolve().relative_to(tmp_path.resolve())) for p in m.compiled_tus)
    assert got == ["dll/d3d10/listed.c", "dll/d3d10/main.c", "dll/d3dcompiler_43/blob.c"]


def test_a_quoted_define_value_survives_into_a_valid_bash_array(tmp_path):
    # dwrite: `add_definitions(-DSONAME_LIBFREETYPE="libfreetype")`. str.strip('"') ate the
    # closing quote, the compile db added a shell-escaped twin, and the emitted VER_DEFS
    # line was a bash syntax error that broke gen_driver_types.sh for EVERY driver.
    import shlex
    import subprocess

    from rustconv.profile_derive import _default_ver_defs, _expand, parse_cmakelists

    assert _expand('-DX="y"', {}) == ['-DX="y"']
    assert _expand('"a b"', {}) == ["a b"]
    mod = tmp_path / "dll" / "dw"
    mod.mkdir(parents=True)
    (mod / "a.c").write_text("")
    (mod / "CMakeLists.txt").write_text(
        'add_definitions(-DSONAME_LIBFREETYPE="libfreetype")\n'
        "add_library(dw MODULE a.c)\nset_module_type(dw win32dll)\n"
    )
    m = parse_cmakelists(mod / "CMakeLists.txt", tmp_path, arch="amd64")
    defs = _default_ver_defs(m, ['-DSONAME_LIBFREETYPE=\\"libfreetype\\"'])
    assert [d for d in defs if "SONAME" in d] == ['-DSONAME_LIBFREETYPE="libfreetype"']
    line = "A=( " + " ".join(shlex.quote(d) for d in defs) + ' ); printf "%s\\n" "${A[@]}"'
    out = subprocess.run(["bash", "-c", line], capture_output=True, text=True, check=True)
    assert '-DSONAME_LIBFREETYPE="libfreetype"' in out.stdout.splitlines()


def test_a_usermode_module_gets_ntdll_sys_opaque_types_whole(tmp_path):
    """shlwapi: ntdll-sys forward-declares IStream/IStreamVtbl/tagSTATSTG as
    `{ _unused: [u8; 0] }`; five arms hand-wrote the UNBLOCK. Derived now, typedefs included."""
    from types import SimpleNamespace

    from rustconv.profile_derive import opaque_types_to_unblock

    sys_dir = tmp_path / "sdk/lib/rust/ntdll-sys/src"
    sys_dir.mkdir(parents=True)
    (sys_dir / "bindgen_amd64.rs").write_text(
        "pub struct IStream {\n    _unused: [u8; 0],\n}\n"
        "pub struct tagSTATSTG {\n    _unused: [u8; 0],\n}\n"
        "pub struct _UNUSED_HERE {\n    _unused: [u8; 0],\n}\n"
        "pub type STATSTG = tagSTATSTG;\npub type LPSTATSTG = *mut STATSTG;\n"
    )
    hdr = tmp_path / "objidl.h"
    hdr.write_text(
        "typedef struct tagSTATSTG { int x; } STATSTG;\ninterface IStream { int y; };\n"
        "struct _UNUSED_HERE { int z; };\n"
    )
    tu = tmp_path / "a.c"
    tu.write_text("void f(IStream *s, STATSTG *st) {}\n")
    dp = SimpleNamespace(
        env=SimpleNamespace(repo_root=tmp_path),
        module=SimpleNamespace(is_usermode=True, compiled_tus=[tu]),
        closure=SimpleNamespace(headers={hdr: SimpleNamespace(kind="sdk")}),
        allow_files=[r".*objidl\.h"],
    )
    got = opaque_types_to_unblock(dp)  # type: ignore[arg-type]
    assert {"IStream", "tagSTATSTG", "STATSTG", "LPSTATSTG"} <= set(got)
    assert "_UNUSED_HERE" not in got and "UNUSED_HERE" not in got


def test_an_exclusion_only_some_tus_define_stays_out_of_the_island():
    """shlwapi: ordinal.c's NO_SHLWAPI_PATH hid url.c's PARSEDURL for the whole island."""
    from rustconv.profile_derive import partial_exclusions

    ordinal = ["#define NO_SHLWAPI_PATH", "#define NONAMELESSUNION", '#include "shlwapi.h"']
    url = ["#define NONAMELESSUNION", '#include "shlwapi.h"']
    both = ["#define WIN32_LEAN_AND_MEAN", '#include "shlwapi.h"']
    assert partial_exclusions([ordinal, url]) == {"NO_SHLWAPI_PATH"}
    assert partial_exclusions([both, both]) == set()


def test_a_layout_define_only_some_tus_set_stays_out_of_the_island(tmp_path):
    """rpcrt4: ndr_typelib.c's USE_STUBLESS_PROXY gave CInterfaceProxyHeader a leading
    pStublessProxyInfo for all 22 TUs, and every stubless proxy vtable filled one slot late."""
    from rustconv.profile_derive import partial_layout_defines

    hdr = tmp_path / "rpcproxy.h"
    hdr.write_text(
        "typedef struct tagCInterfaceProxyHeader {\n#ifdef USE_STUBLESS_PROXY\n"
        "  const void *pStublessProxyInfo;\n#endif\n  const IID *piid;\n} CInterfaceProxyHeader;\n"
        "#ifdef COBJMACROS\n#define IFoo_Bar(p) (p)->lpVtbl->Bar(p)\n#endif\n"
    )
    typelib = ["#define COBJMACROS", "#define USE_STUBLESS_PROXY", '#include "rpcproxy.h"']
    cpsf = ['#include "rpcproxy.h"']
    assert partial_layout_defines([typelib, cpsf], [hdr]) == {"USE_STUBLESS_PROXY"}
    # Every TU agreeing is not a per-TU switch, and a define tested outside any struct body
    # (COBJMACROS) changes no layout.
    assert partial_layout_defines([typelib, typelib], [hdr]) == set()
    assert partial_layout_defines([["#define COBJMACROS"], cpsf], [hdr]) == set()


def test_a_target_property_genex_in_compile_definitions_is_expanded(tmp_path):
    # shlwapi_autocomp: target_compile_definitions(... $<TARGET_PROPERTY:shlwapi_shims,
    # COMPILE_DEFINITIONS>) reached gen_driver_types.sh literally and broke the script.
    from rustconv.profile_derive import parse_cmakelists

    mod = tmp_path / "dll" / "m"
    mod.mkdir(parents=True)
    (mod / "a.cpp").write_text("")
    (mod / "b.c").write_text("")
    (mod / "CMakeLists.txt").write_text(
        "add_library(m_a OBJECT a.cpp)\n"
        "target_compile_definitions(m_a PRIVATE $<TARGET_PROPERTY:m_b,COMPILE_DEFINITIONS>)\n"
        "add_library(m_b OBJECT b.c)\n"
        "target_compile_definitions(m_b PRIVATE UNICODE _UNICODE)\n"
    )
    m = parse_cmakelists(mod / "CMakeLists.txt", tmp_path, arch="amd64", target="m_a")
    assert "-DUNICODE" in m.definitions and "-D_UNICODE" in m.definitions
    assert not any("TARGET_PROPERTY" in d for d in m.definitions)


# ---------------------------------------------------------------------------
# DirectMusic shapes (2026-12-05)
# ---------------------------------------------------------------------------


def test_literal_source_entry_expands_variables(tmp_path):
    """dmime compiles dmusic's shared TUs as `${REACTOS_SOURCE_DIR}/.../dmobject.c` straight
    from its add_library list. Classified unexpanded, that was a path under the module dir
    that does not exist, and derive crashed reading it."""
    root = tmp_path
    (root / "dll/a").mkdir(parents=True)
    (root / "dll/b").mkdir(parents=True)
    (root / "dll/a/own.c").write_text("int own(void) { return 0; }\n")
    (root / "dll/b/shared.c").write_text("int shared(void) { return 1; }\n")
    (root / "dll/a/CMakeLists.txt").write_text(
        "add_library(a_shims OBJECT own.c ${REACTOS_SOURCE_DIR}/dll/b/shared.c)\n"
        "set_module_type(a_shims win32dll)\n"
    )
    m = parse_cmakelists(root / "dll/a/CMakeLists.txt", root, target="a_shims")
    assert sorted(p.relative_to(root).as_posix() for p in m.compiled_tus) == [
        "dll/a/own.c",
        "dll/b/shared.c",
    ]


def test_unguarded_header_reached_through_another_is_included_once(tmp_path):
    """The wrapper is a union of TU prologues: dmobject.c includes "dmobject.h" directly,
    the other TUs reach it through "dmusic_private.h", and dmobject.h has no guard."""
    from rustconv.profile_derive import _is_include_guarded, drop_unguarded_reincludes

    (tmp_path / "dmobject.h").write_text("struct chunk_entry { int x; };\n")
    (tmp_path / "dmusic_private.h").write_text(
        '#ifndef DMP\n#define DMP\n#include "dmobject.h"\n#endif\n'
    )
    (tmp_path / "guarded.h").write_text("/* c */\n#pragma once\nstruct g { int y; };\n")
    assert not _is_include_guarded((tmp_path / "dmobject.h").read_text())
    assert _is_include_guarded((tmp_path / "dmusic_private.h").read_text())
    assert _is_include_guarded((tmp_path / "guarded.h").read_text())
    wrapper = ['#include "dmobject.h"', "#include <windows.h>", '#include "dmusic_private.h"']
    assert drop_unguarded_reincludes(wrapper, [tmp_path]) == ["dmobject.h"]
    assert wrapper == ["#include <windows.h>", '#include "dmusic_private.h"']
    # Alone, or reached by nothing else, it stays.
    alone = ['#include "dmobject.h"', "#include <windows.h>"]
    assert drop_unguarded_reincludes(alone, [tmp_path]) == []
    assert len(alone) == 2


def test_token_pasted_xmacro_enumerators_are_owned():
    """uxtheme: schemadef.h's TM_PROP(value, prefix, name, type) is `prefix##_##name =
    (value),`, so tmschema.h's `TM_PROP(203, TMT, BOOL, BOOL)` makes TMT_BOOL, which no
    header spells. All 24 TMT_* case labels were reported UNOWNED and blocked the module."""
    from rustconv.profile_derive import pasted_enumerators

    root = Path(__file__).resolve().parents[3] / "sdk/include/psdk"
    got = pasted_enumerators(
        [root / "schemadef.h", root / "tmschema.h"],
        frozenset({"TMT_BOOL", "TMT_COLOR", "BT_IMAGEFILE", "NOT_A_THING"}),
    )
    owned = got[root / "tmschema.h"]
    assert owned["TMT_BOOL"] == ("enum", "203")
    assert owned["TMT_COLOR"] == ("enum", "204")
    assert "NOT_A_THING" not in owned


def test_sys_crate_comes_from_the_output_crates_declared_dependency(tmp_path):
    """jscript-rust depends on com-sys (VARENUM lives there). Resolving to the ntdll-sys
    default reported every VT_* case label as a blocking SWITCH_CONST_IN_BASE_HEADER."""
    from rustconv.profile_derive import resolve_sys_crate

    rust = tmp_path / "sdk/lib/rust"
    for d in ("com-sys/src", "jscript-rust"):
        (rust / d).mkdir(parents=True)
    (rust / "jscript-rust/Cargo.toml").write_text(
        '[dependencies]\npanic-common = { path = "x" }\ncom-sys = { path = "../com-sys" }\n'
    )
    assert resolve_sys_crate(tmp_path, "jscript", True) == "com-sys"
    assert resolve_sys_crate(tmp_path, "nosuch", True) == "ntdll-sys"


def test_the_output_crates_cargo_toml_outranks_a_crate_merely_named_like_the_module(tmp_path):
    """hid-sys (the HID parser island) exists, but hid-rust imports ntdll-sys; the kernel's
    dbgprint-rust (ntkrnl-sys) shares a stem with the user-mode dbgprint_app-rust. Both
    resolved to the wrong substrate before the output crate was asked first."""
    import pytest

    from rustconv.profile_derive import ProfileDeriveError, resolve_sys_crate

    rust = tmp_path / "sdk/lib/rust"
    for d in ("hid-sys/src", "ntdll-sys/src", "ntkrnl-sys/src", "a-sys/src", "b-sys/src"):
        (rust / d).mkdir(parents=True)
    for crate, deps in (
        ("hid-rust", "ntdll-sys"),
        ("dbgprint-rust", "ntkrnl-sys"),
        ("dbgprint_app-rust", "ntdll-sys"),
        ("two-rust", "a-sys\nb-sys"),
        ("ndis-rust", "ntkrnl-sys\na-sys"),
    ):
        (rust / crate).mkdir()
        body = "".join(f'{d} = {{ path = "../{d}" }}\n' for d in deps.split("\n"))
        (rust / crate / "Cargo.toml").write_text("[dependencies]\n" + body)
    assert resolve_sys_crate(tmp_path, "hid", True, "hid") == "ntdll-sys"
    assert resolve_sys_crate(tmp_path, "dbgprint", True, "dbgprint_app") == "ntdll-sys"
    # Without the crate (a module not scaffolded yet) the old guesses still answer.
    assert resolve_sys_crate(tmp_path, "hid", True) == "hid-sys"
    # A secondary island beside the mode's substrate: the substrate is the answer.
    assert resolve_sys_crate(tmp_path, "ndis", False, "ndis") == "ntkrnl-sys"
    with pytest.raises(ProfileDeriveError, match="several"):
        resolve_sys_crate(tmp_path, "two", True, "two")


@pytest.mark.skipif(
    not (Path(__file__).resolve().parents[3] / "build-i386/dll/win32/jscript/jsdisp.h").is_file(),
    reason="jscript's TUs include its MIDL-generated jsdisp.h/jscript_classes.h, which only a "
    "full configure+build makes (`build --headers` does not): ./vibeos-cli build --arch i386",
)
def test_translate_sys_crate_outranks_the_on_disk_guess(monkeypatch):
    """`translate --sys-crate X` must audit against X. It used to fall back to
    resolve_sys_crate's guess, so mshtml (no crate yet) was audited against ntdll-sys while
    translating against com-sys and 15 VT_* labels com-sys carries blocked payment. Here the
    converse: the on-disk guess says com-sys, an explicit ntdll-sys must still win.

    The guess is stubbed rather than read from jscript-rust: that crate was re-ported onto
    ntdll-sys with VT_* seeded into its prelude, and the test went red on a tree change that
    had nothing to do with what it guards."""
    from rustconv import profile_derive
    from rustconv.profile_derive import derive_source

    guessed: list[str] = []

    def guess(*_a, **_k):
        guessed.append("com-sys")
        return "com-sys"

    monkeypatch.setattr(profile_derive, "resolve_sys_crate", guess)
    root = Path(__file__).resolve().parents[3]
    src = root / "dll/win32/jscript/jscript_main.c"
    dp = derive_source(
        src,
        root,
        arch="i386",
        preferred_target="jscript",
        usermode=True,
        focus=True,
        sys_crate="ntdll-sys",
    )
    assert dp.module.sys_crate == "ntdll-sys"
    assert not any("(com-sys)" in f.detail for f in dp.findings)


def test_autoconf_have_macro_config_h_never_mentions_is_off(tmp_path):
    """winhttp's session.c guards <CoreServices/CoreServices.h> with
    HAVE_CORESERVICES_CORESERVICES_H, which config.h neither defines nor #undefs; the island
    wrapper asked for the macOS header."""
    import subprocess

    from rustconv.profile_derive import _foreign_build_flags

    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    tu = tmp_path / "a.c"
    tu.write_text(
        "#ifdef HAVE_FROB_H\n#include <frob.h>\n#endif\n#ifdef KEEP_ME\n#include <x.h>\n#endif\n"
        "#include <windef.h>\nint f(void);\n"
    )
    subprocess.run(["git", "-C", str(tmp_path), "add", "a.c"], check=True)
    out = _foreign_build_flags([tu], tmp_path, set())
    assert "HAVE_FROB_H" in out
    assert "KEEP_ME" not in out


def test_a_self_referencing_list_variable_expands_without_recursing_forever():
    # msi: set(IDL_FLAGS ${IDL_FLAGS} --prefix-server=s_) stores its own reference in a list.
    from rustconv.profile_derive import _expand

    out = _expand("${IDL_FLAGS}", {"IDL_FLAGS": ["${IDL_FLAGS}", "--prefix-server=s_"]})
    assert "--prefix-server=s_" in out


def test_a_merged_define_lands_just_before_what_it_configures_not_ahead_of_other_tus():
    # rpcrt4: rpc_transport.c then unix_func.c. _INC_WINDOWS (a faked windows.h guard) must
    # not precede ws2tcpip.h, whose winsock2.h then skips windows.h.
    from rustconv.profile_derive import merge_prologue

    merged: list[str] = []
    merge_prologue(
        merged,
        [
            '#include "ntstatus.h"',
            "#define WIN32_NO_STATUS",
            '#include "ws2tcpip.h"',
            '#include "windef.h"',
        ],
    )
    merge_prologue(
        merged,
        [
            "#define WIN32_NO_STATUS",
            "#define _INC_WINDOWS",
            "#include <windef.h>",
            "#include <winsock2.h>",
        ],
    )
    assert merged.index("#define _INC_WINDOWS") > merged.index('#include "ws2tcpip.h"')
    assert merged.index("#define _INC_WINDOWS") < merged.index('#include "windef.h"')


def test_wrapper_lines_survive_bash_ansi_c_quoting():
    # wbemprox's builtin.c: an apostrophe in a comment ended WRAPPER_INC=$'...' early.
    import subprocess

    from rustconv.profile_derive import ansi_c_quoted_lines

    lines = ['#include "devpkey.h" /* Wine\'s setupapi.h pulls it in */', "#define X a\\b"]
    out = subprocess.run(
        ["bash", "-c", f"W=$'{ansi_c_quoted_lines(lines)}'; printf '%s' \"$W\""],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    assert out.split("\n") == lines


def test_a_case_label_guarded_by_its_own_definition_is_marked_self_guarded(tmp_path):
    # msacm32's format.c: `#if defined(WM_CONTEXTHELP) case WM_CONTEXTHELP:` -- nothing
    # defines it, so the arm is dead, not a silent catch-all.
    tu = tmp_path / "f.c"
    tu.write_text(
        "int f(int m) {\n  switch (m) {\n"
        "#if defined(A_HELP)\n  case A_HELP: return 1;\n#endif\n"
        "#ifdef B_HELP\n  case B_HELP: return 2;\n#else\n  case C_LIVE: return 3;\n#endif\n"
        "  case D_PLAIN: return 4;\n  }\n  return 0;\n}\n"
    )
    got = {c.ident: c.self_guarded for c in find_switch_constants([tu], tmp_path)}
    assert got == {"A_HELP": True, "B_HELP": True, "C_LIVE": False, "D_PLAIN": False}


def test_prelude_provided_names_follows_a_crate_glob_reexport(tmp_path):
    """ole32-rust transcribed CF_*/WM_* into win_consts.rs and globbed it into the prelude --
    the fix SWITCH_CONST_IN_BASE_HEADER asks for -- and the check went on reporting them."""
    from rustconv.profile_derive import prelude_provided_names

    (tmp_path / "prelude.rs").write_text(
        "pub use crate::win_consts::*;\npub use crate::nested::*;\npub use core::ptr::*;\n"
    )
    (tmp_path / "win_consts.rs").write_text(
        "pub const CF_BITMAP: u32 = 2;\nconst PRIVATE: u32 = 1;\n"
    )
    (tmp_path / "nested").mkdir()
    (tmp_path / "nested" / "mod.rs").write_text(
        "pub use crate::win_consts::*;\npub const WM_TIMER: u32 = 0x113;\n"
    )
    names = prelude_provided_names(tmp_path / "prelude.rs")
    assert {"CF_BITMAP", "WM_TIMER"} <= names
    assert "PRIVATE" not in names


@pytest.mark.skipif(
    not (Path(__file__).resolve().parents[3] / "build-amd64/compile_commands.json").is_file(),
    reason="needs a configured build-amd64: ./vibeos-cli build --arch amd64",
)
def test_a_switch_const_in_another_tu_does_not_block_this_one():
    """ole32's clipboard.c and ole2.c `case` on WM_* labels com-sys lacks. That is a reason
    not to buy THOSE files, and it used to block a 16-function stg_prop.c re-buy too."""
    from rustconv.profile_derive import derive_source

    root = Path(__file__).resolve().parents[3]
    dp = derive_source(
        root / "dll/win32/ole32/stg_prop.c",
        root,
        arch="amd64",
        preferred_target="ole32",
        usermode=True,
        focus=True,
        sys_crate="com-sys",
    )
    codes = lambda fs: [f for f in fs if f.code == "SWITCH_CONST_IN_BASE_HEADER"]  # noqa: E731
    assert codes(dp.errors), "fixture went stale: ole32 no longer has any such label"
    assert not codes(dp.blocking_errors("dll/win32/ole32/stg_prop.c"))
    assert codes(dp.blocking_errors("dll/win32/ole32/clipboard.c"))


def test_a_comment_opened_after_an_include_does_not_leak_into_the_prologue():
    # wintrust crypt.c: `#include <stdlib.h>   /* ...` continues for two more lines.
    text = (
        "#include <stdarg.h>\n"
        "#include <stdlib.h>   /* moved to plain\n"
        "                         malloc/free */\n"
        "#include <stdio.h>\n"
        "int x;\n"
    )
    from rustconv.profile_derive import _prologue_lines

    lines = _prologue_lines(text)
    assert [ln.strip() for ln in lines if ln.strip()] == [
        "#include <stdarg.h>",
        "#include <stdlib.h>",
        "#include <stdio.h>",
    ]


def test_a_mixed_module_islanded_over_its_c_tus_parses_as_c(tmp_path):
    # The whole module is C++-islanded (the cppapp lane's rule, kept); derived over the C TUs
    # a C port buys -- what `port derive` now does -- the same module islands as C.
    root = _cpp_module(tmp_path)
    full = derive(_mod(tmp_path), root)
    assert "LANG_ARGS=( -x c++ -std=gnu++17 )" in emit_profile(full)
    c_tus = tuple(p for p in full.module.compiled_tus if p.suffix == ".c")
    assert c_tus
    assert "LANG_ARGS" not in emit_profile(derive(_mod(tmp_path), root, sources=c_tus))


def test_a_static_library_compiled_unicode_is_unicode(tmp_path):
    """shellfind: no set_module_type (a static library), `add_definitions(-DUNICODE)`. Derived
    as ANSI, its island kept ntdll-sys's `TCHAR = c_char` (no TCHAR UNBLOCK)."""
    cmake = (
        "add_definitions(-DUNICODE -D_UNICODE)\n"
        "list(APPEND SOURCE main.c helper.c)\n"
        "add_library(widget ${SOURCE})\n"
    )
    root = _basic_module(tmp_path, cmake=cmake)
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    assert m.unicode is True


def test_a_static_library_without_unicode_stays_ansi(tmp_path):
    cmake = "list(APPEND SOURCE main.c helper.c)\nadd_library(widget ${SOURCE})\n"
    root = _basic_module(tmp_path, cmake=cmake)
    m = parse_cmakelists(_mod(tmp_path) / "CMakeLists.txt", root)
    assert m.unicode is False
