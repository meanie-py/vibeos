"""`port resolve` and the callees of the prelude's `macro_rules!` bodies.

midimap's generated `strcmpW!`/`strcpyW!` (wine/unicode.h, lowered by `port macros`) expand to
`wcscmp(..)`/`wcscpy(..)`. rustc reports such a callee only where a module INVOKES the macro,
and `port macros` runs after resolve, so nothing declared them and a lane hand-wrote the
externs. Resolve now probes every macro-body callee and resolves it like any other use: from
the module's own header prototype and an import library's exports, or listed and owed.
"""

from __future__ import annotations

import json
import re
import subprocess
from pathlib import Path

import pytest

from rustconv import c2rust_anchor, port, prelude_resolve, sdk_facts

SDK_BLOCK = (
    "// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion "
    "(generated -- re-run `rustconv port macros`) ====\n"
    "#[macro_export] macro_rules! strcmpW { ($p0:expr, $p1:expr $(,)?) => "
    "{ wcscmp((($p0) as _), (($p1) as _)) }; } // gen:190f72af0ac0\n"
    "#[macro_export] macro_rules! MyBox { ($t:expr) => "
    "{ MessageBoxW(0 as _, $t, 0 as _, 0) }; } // gen:000000000000\n"
    "pub use crate::{strcmpW, MyBox};\n"
    "// ==== end SDK header macros ====\n"
)


def test_macro_body_calls_reads_free_callees_only():
    text = (
        SDK_BLOCK + "// ==== port macros: the module's own C macros (generated) ====\n"
        "#[macro_export] macro_rules! LOCAL { ($p:expr) => {{ let f = |q: u32| q; "
        "helper_from_c($p.as_ptr(), f(1), core::mem::zeroed(), $crate::inner(), "
        '"lstrlenW(x)") }}; }\n'
        "// ==== end ====\n"
        "// hand-written\n"
        "#[macro_export] macro_rules! HAND {\n"
        "    ($a:expr) => {{\n"
        "        const fn __elem<T>(_: *const T) -> usize { 0 }\n"
        "        #[allow(unused)] if Some($a).is_some() { __elem(&$a); $a(); _wcsicmp($a, $a) } "
        "else { 0 } // GetTickCount()\n"
        "    }};\n"
        "}\n"
    )
    calls = prelude_resolve.macro_body_calls(text)
    assert calls == {
        "wcscmp": {"strcmpW"},
        "MessageBoxW": {"MyBox"},
        "helper_from_c": {"LOCAL"},
        "_wcsicmp": {"HAND"},
    }


def test_invoked_macros_counts_calls_not_reexports(tmp_path):
    src = tmp_path / "src"
    (src / "m").mkdir(parents=True)
    (src / "prelude.rs").write_text(SDK_BLOCK)
    (src / "m" / "a.rs").write_text("fn f() { if strcmpW!(a, b) == 0 {} } // MyBox!(x)\n")
    got = prelude_resolve.invoked_macros(src)
    assert "strcmpW" in got and "MyBox" not in got


def _msg(text, code, file, package="fx-rust", expansion=None):
    span = {"file_name": file, "line_start": 3, "is_primary": True, "expansion": expansion}
    return json.dumps(
        {
            "reason": "compiler-message",
            "package_id": f"path+file:///w/{package}#0.1.0",
            "message": {
                "message": text,
                "code": {"code": code},
                "level": "error",
                "spans": [span],
            },
        }
    )


def test_unresolved_attributes_macro_spans_and_the_probe_to_the_crate(monkeypatch, tmp_path):
    """E0425 inside this prelude's `#[macro_export]` macro, invoked from a module, is spanned
    at the PRELUDE line with the module as the expansion site -- and is this crate's. The
    probe's E0432 is read as a missing value; another package's errors are not ours."""
    lines = [
        _msg(
            "cannot find function `wcscmp` in this scope",
            "E0425",
            "fx-rust/src/prelude.rs",
            expansion={
                "macro_decl_name": "strcmpW!",
                "span": {"file_name": "fx-rust/src/fx/fx.rs", "line_start": 62},
            },
        ),
        _msg("unresolved import `self::MessageBoxW`", "E0432", "fx-rust/src/prelude.rs"),
        # A module's own failed `self::` import is not the probe.
        _msg("unresolved import `self::nested`", "E0432", "fx-rust/src/fx/fx.rs"),
        # A path dependency that fails to build reports under ITS package.
        _msg("cannot find function `dep_only` in this scope", "E0425", "dep/src/lib.rs", "dep"),
    ]

    def fake_run(cmd, **kw):
        return subprocess.CompletedProcess(cmd, 101, "\n".join(lines), "")

    monkeypatch.setattr(prelude_resolve.subprocess, "run", fake_run)
    got = prelude_resolve.unresolved("fx-rust", "x86_64-pc-windows-gnu", tmp_path, tmp_path)
    assert got == {"wcscmp": {"value"}, "MessageBoxW": {"value"}}


def test_package_names_old_and_new_id_formats():
    assert prelude_resolve._package_name("path+file:///w/fx-rust#0.1.0") == "fx-rust"
    assert prelude_resolve._package_name("path+file:///w/dir#fx-rust@0.1.0") == "fx-rust"
    assert prelude_resolve._package_name("fx-rust 0.1.0 (path+file:///w/fx-rust)") == "fx-rust"


# --------------------------------------------------------------------------------------
# A fixture module + crate, through the real `stage_resolve`. Only the external tools are
# faked: rustc (from the prelude text), c2rust's extern output and clang's i386 type of each
# function (what the module's headers declare), and the import libraries' export tables.
# --------------------------------------------------------------------------------------

#: What the module's headers declare, as c2rust prints it and clang types it on i386.
HEADER = {
    "wcscmp": (
        "    pub fn wcscmp(_Str1: *const wchar_t, _Str2: *const wchar_t) -> ::core::ffi::c_int;",
        "int (*)(const wchar_t *, const wchar_t *) __attribute__((cdecl))",
    ),
    "MessageBoxW": (
        "    pub fn MessageBoxW(hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: UINT)"
        " -> ::core::ffi::c_int;",
        "int (*)(HWND, LPCWSTR, LPCWSTR, UINT) __attribute__((stdcall))",
    ),
    "HeaderInline": (
        "    pub fn HeaderInline(x: ::core::ffi::c_int) -> ::core::ffi::c_int;",
        "int (*)(int) __attribute__((cdecl))",
    ),
}


def _fixture(tmp_path: Path, macros: str, module: str) -> Path:
    mod = tmp_path / "dll" / "fx"
    mod.mkdir(parents=True)
    (mod / "fx.c").write_text("int fx(void) { return 0; }\n")
    (mod / "CMakeLists.txt").write_text("add_library(fx MODULE fx.c)\n")
    crate = tmp_path / "sdk" / "lib" / "rust" / "fx-rust"
    (crate / "src" / "fx").mkdir(parents=True)
    (crate / "Cargo.toml").write_text('[package]\nname = "fx-rust"\nversion = "0.1.0"\n')
    (crate / "src" / "lib.rs").write_text("pub mod prelude;\npub mod types;\npub mod fx;\n")
    (crate / "src" / "types.rs").write_text("pub type wchar_t = u16;\npub type UINT = u32;\n")
    (crate / "src" / "prelude.rs").write_text(
        "#![allow(non_snake_case)]\npub use crate::types::*;\n\n" + macros
    )
    (crate / "src" / "fx" / "fx.rs").write_text("use crate::prelude::*;\n" + module)
    state = {
        "stem": "fx",
        "module_dir": "dll/fx",
        "crate": "fx-rust",
        "tus": ["dll/fx/fx.c"],
        "usermode": True,
        "stages": [{"stage": "integrate", "seconds": 0, "at": "x"}],
    }
    (tmp_path / "state" / "fx").mkdir(parents=True)
    (tmp_path / "state" / "fx" / "state.json").write_text(json.dumps(state))
    return crate / "src" / "prelude.rs"


def _fake_rustc(prelude: Path):
    """rustc's answer, read off the prelude: a macro-body callee no `fn` declares is missing --
    E0425 where a module invokes the macro, E0432 at the probe's `use self::X as _;`."""

    def unresolved(crate, triple, workspace, target_dir):
        text = prelude.read_text()
        declared = set(re.findall(r"\bfn\s+(\w+)", text))
        out: dict[str, set[str]] = {}
        for name in re.findall(r"use self::(\w+) as _;", text):
            if name not in declared:
                out[name] = {"value"}
        return out

    return unresolved


@pytest.fixture
def tree(tmp_path, monkeypatch):
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "STATE_ROOT", tmp_path / "state")
    monkeypatch.setattr(
        c2rust_anchor,
        "_native_text",
        lambda f, arch: 'extern "C" {\n' + "\n".join(s for s, _ in HEADER.values()) + "\n}\n",
    )
    monkeypatch.setattr(
        sdk_facts,
        "_function_types",
        lambda repo, tu, names: {n: HEADER[n][1] for n in names if n in HEADER},
    )
    # msvcrt exports wcscmp, user32 MessageBoxW; nothing exports the header inline.
    exports = {"wcscmp", "MessageBoxW"}
    monkeypatch.setattr(
        prelude_resolve, "module_exports", lambda d, r, every_arch=True: set(exports)
    )
    monkeypatch.setattr(prelude_resolve, "workspace_items", lambda *a, **k: {})
    # Re-islanding a type gap runs derive + bindgen; the fixture has no type gaps to close.
    monkeypatch.setattr(port, "_resolve_island_types", lambda state, names: set())
    return tmp_path


def test_a_callee_only_a_macro_body_names_gets_the_headers_extern(tree, monkeypatch):
    prelude = _fixture(
        tree,
        SDK_BLOCK,
        "pub fn f(a: *const u16) -> i32 { unsafe { strcmpW!(a, a) + MyBox!(a) } }\n",
    )
    monkeypatch.setattr(prelude_resolve, "unresolved", _fake_rustc(prelude))
    port.stage_resolve("fx", max_passes=2)
    text = prelude.read_text()
    c_block = re.search(r'extern "C" \{\n(.*?)\n\}', text, re.S)
    sys_block = re.search(r'extern "system" \{\n(.*?)\n\}', text, re.S)
    assert c_block and "pub fn wcscmp(_Str1: *const wchar_t, _Str2: *const wchar_t)" in (
        c_block.group(1)
    ), text
    assert sys_block and "pub fn MessageBoxW(hWnd: HWND, lpText: LPCWSTR" in sys_block.group(1)
    assert prelude_resolve.PROBE_BEGIN not in text, "the probe never outlives the run"
    state = json.loads((tree / "state" / "fx" / "state.json").read_text())
    assert state["stages"][-1]["macro_unresolved"] == []
    assert port.owed_stages(state) == []


def test_a_callee_nothing_declares_is_listed_owed_and_never_invented(tree, monkeypatch, capsys):
    macros = (
        "#[macro_export] macro_rules! USE_INLINE { ($x:expr) => { HeaderInline($x) }; }\n"
        "#[macro_export] macro_rules! NEVER_USED { () => { __builtin_va_start(0, 0) }; }\n"
        "pub use crate::{USE_INLINE, NEVER_USED};\n"
    )
    prelude = _fixture(tree, macros, "pub fn f() -> i32 { unsafe { USE_INLINE!(1) } }\n")
    monkeypatch.setattr(prelude_resolve, "unresolved", _fake_rustc(prelude))
    port.stage_resolve("fx", max_passes=2)
    text = prelude.read_text()
    assert "fn HeaderInline" not in text and "fn __builtin_va_start" not in text
    out = capsys.readouterr().out
    assert "OWED" in out and "HeaderInline (USE_INLINE!)" in out
    assert "__builtin_va_start (NEVER_USED!)" in out
    state = json.loads((tree / "state" / "fx" / "state.json").read_text())
    last = state["stages"][-1]
    assert last["macro_unresolved"] == ["HeaderInline"]
    assert last["macro_unresolved_uninvoked"] == ["__builtin_va_start"]
    assert port.owed_stages(state) == ["resolve"]
    port.stage_status("fx")
    status = capsys.readouterr().out
    assert "owed by hand" in status and "HeaderInline" in status
    assert "port resolve fx" in status


def test_macros_owes_resolve_when_its_bodies_call_undeclared_names():
    st = {
        "stages": [
            {"stage": "translate"},
            {"stage": "integrate"},
            {"stage": "resolve"},
            {"stage": "macros", "body_calls": ["wcscmp"]},
        ]
    }
    assert port.owed_stages(st) == ["resolve"]
    # resolve declared wcscmp; the chain then owes macros (resolve -> macros, as before), and
    # that run finds every callee declared, so the two converge instead of ping-ponging.
    st["stages"].append({"stage": "resolve", "macro_unresolved": []})
    assert port.owed_stages(st) == ["macros"]
    st["stages"].append({"stage": "macros", "body_calls": []})
    assert port.owed_stages(st) == []


# --------------------------------------------------------------------------------------
# The module's OWN still-compiled C objects are an extern authority, and resolve never drops
# a used extern in silence (avifil32's `avifil32_DllGetClassObject`, defined by rpcproxy.h's
# DLLDATA_ROUTINES under ENTRY_PREFIX in widl's generated proxy.dlldata.c).
# --------------------------------------------------------------------------------------

_TOOLS = Path(__file__).resolve().parents[3] / ".build-tools" / "llvm-mingw" / "bin"


def _shim_module(tmp_path: Path) -> Path:
    mod = tmp_path / "dll" / "fx"
    mod.mkdir(parents=True, exist_ok=True)
    (mod / "fx.c").write_text("int fx(void) { return 0; }\n")
    (mod / "guid.c").write_text("int fx_guid_helper(int a)\n{\n    return a;\n}\n")
    (mod / "CMakeLists.txt").write_text(
        "add_rpcproxy_files(fx.idl)\n"
        "add_library(fx_shims OBJECT\n"
        "    # gone.c  # replaced by Rust\n"
        "    fx.c guid.c ${CMAKE_CURRENT_BINARY_DIR}/proxy.dlldata.c)\n"
        "add_cargo_module(fx fx-cargo fx.dll KIND win32dll)\n"
    )
    return mod


@pytest.mark.skipif(not (_TOOLS / "llvm-nm").is_file(), reason="needs the llvm-mingw toolchain")
def test_own_c_objects_define_names_by_symbol_table_and_by_text(tmp_path):
    mod = _shim_module(tmp_path)
    (tmp_path / ".build-tools" / "llvm-mingw").mkdir(parents=True)
    (tmp_path / ".build-tools" / "llvm-mingw" / "bin").symlink_to(_TOOLS)
    objdir = tmp_path / "build-i386" / "dll" / "fx" / "CMakeFiles" / "fx_shims.dir"
    objdir.mkdir(parents=True)
    # A macro-built definition, as DLLDATA_ROUTINES is: no text scan can see the name.
    gen = tmp_path / "proxy.dlldata.c"
    gen.write_text(
        "#define PFX(n) fx_##n\n"
        "long __attribute__((stdcall)) PFX(DllGetClassObject)(void *a, void *b, void **c)"
        " { return 0; }\n"
    )
    subprocess.run(
        [str(_TOOLS / "i686-w64-mingw32-clang"), "-c", str(gen), "-o",
         str(objdir / "proxy.dlldata.c.obj")],
        check=True,
    )  # fmt: skip
    # A stale object of a TRANSLATED TU (the pre-flip build's) is not a definition.
    (objdir / "fx.c.obj").write_bytes((objdir / "proxy.dlldata.c.obj").read_bytes())
    got = prelude_resolve.own_c_object_symbols(mod, tmp_path, {mod / "fx.c"})
    assert "fx_DllGetClassObject" in got  # i386 `_fx_DllGetClassObject@12`, undecorated
    assert "fx_guid_helper" in got and "fx" not in got


def test_an_extern_only_the_modules_own_objects_define_survives_a_rerun(tree, monkeypatch):
    prelude = _fixture(
        tree,
        "// ==== port externs: C functions declared outside the island -- c2rust signature, "
        "clang calling convention (generated -- `rustconv port resolve`) ====\n"
        'extern "system" {\n'
        "    pub fn fx_DllGetClassObject(a: *const u8, b: *const u8, c: *mut *mut u8) -> i32;"
        " // factory.c\n}\n// ==== end port externs ====\n",
        "pub fn f() -> i32 { unsafe { fx_DllGetClassObject(0 as _, 0 as _, 0 as _) } }\n",
    )
    _shim_module(tree)
    header_plus = {
        **HEADER,
        "fx_DllGetClassObject": (
            "    pub fn fx_DllGetClassObject(pclsid: *const CLSID, piid: *const IID,"
            " ppv: *mut LPVOID) -> HRESULT;",
            "HRESULT (*)(const CLSID *, const IID *, LPVOID *) __attribute__((stdcall))",
        ),
    }
    monkeypatch.setattr(
        c2rust_anchor,
        "_native_text",
        lambda f, arch: 'extern "C" {\n' + "\n".join(s for s, _ in header_plus.values()) + "\n}\n",
    )
    monkeypatch.setattr(
        sdk_facts,
        "_function_types",
        lambda repo, tu, names: {n: header_plus[n][1] for n in names if n in header_plus},
    )
    monkeypatch.setattr(prelude_resolve, "unresolved", _fake_rustc(prelude))
    # The proxy's object defines it (what own_c_object_symbols reads off llvm-nm, above).
    monkeypatch.setattr(
        prelude_resolve, "own_c_object_symbols", lambda m, r, t: {"fx_DllGetClassObject"}
    )
    port.stage_resolve("fx", max_passes=2)
    text = prelude.read_text()
    assert re.search(r'extern "system" \{\n    pub fn fx_DllGetClassObject\(pclsid', text), text
    state = json.loads((tree / "state" / "fx" / "state.json").read_text())
    assert state["stages"][-1]["unjustified_externs"] == []

    # Nothing justifies it any more (objects unbuilt, no export): dropped LOUDLY, recorded, owed.
    monkeypatch.setattr(prelude_resolve, "own_c_object_symbols", lambda m, r, t: set())
    port.stage_resolve("fx", max_passes=2)
    state = json.loads((tree / "state" / "fx" / "state.json").read_text())
    assert state["stages"][-1]["unjustified_externs"] == ["fx_DllGetClassObject"]
    assert port.owed_stages(state) == ["resolve"]


def test_a_killed_resolve_leaves_no_probe_behind(tmp_path):
    """cmd's resolve, killed by `timeout` (SIGTERM), left the probe's `use self::X as _;` lines
    in the prelude: E0432 in every later check."""
    import os
    import signal

    prelude = tmp_path / "prelude.rs"
    prelude.write_text("pub use crate::types::*;\n")
    with pytest.raises(SystemExit), port._probe_written(prelude, {"__builtin_va_start"}):
        assert "use self::__builtin_va_start as _;" in prelude.read_text()
        os.kill(os.getpid(), signal.SIGTERM)
    assert prelude.read_text() == "pub use crate::types::*;\n"
    assert signal.getsignal(signal.SIGTERM) is signal.SIG_DFL
