"""`port derive` after a translate-first buy: the crate dir holds only translate's assembly.

winhttp, winmm and uxtheme were bought before any scaffold; derive then refused their crates
as "not this module's". Only src/<stem>/<own tu>.rs with no Cargo.toml counts as ours.
"""

from __future__ import annotations

from rustconv.port import _translate_started_crate


def _crate(tmp_path, *files):
    for f in files:
        p = tmp_path / "winhttp-rust" / f
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text("")
    return tmp_path / "winhttp-rust"


TUS = ["dll/win32/winhttp/cookie.c", "dll/win32/winhttp/net.c"]


def test_only_own_tu_output_is_ours(tmp_path):
    c = _crate(tmp_path, "src/winhttp/cookie.rs", "src/winhttp/net.rs")
    assert _translate_started_crate(c, "winhttp-rust", TUS)


def test_a_real_crate_or_foreign_file_is_not(tmp_path):
    c = _crate(tmp_path, "src/winhttp/cookie.rs", "Cargo.toml")
    assert not _translate_started_crate(c, "winhttp-rust", TUS)
    c2 = _crate(tmp_path / "b", "src/winhttp/cookie.rs", "src/lib.rs")
    assert not _translate_started_crate(c2, "winhttp-rust", TUS)
    c3 = _crate(tmp_path / "c", "src/winhttp/other.rs")
    assert not _translate_started_crate(c3, "winhttp-rust", TUS)


def test_resolve_runs_the_full_integrate_on_unintegrated_modules(tmp_path, monkeypatch):
    """uxtheme's modules were bought before the crate had a prelude, so translate's
    integrate was a no-op and `port integrate` was skipped: each kept `use ntdll_sys::nt::*;`
    and could not see the island (~5000 errors). resolve runs the whole integrate stage
    then; an already-integrated crate does not re-run it."""
    import rustconv.port as port

    crate = tmp_path / "uxtheme-rust"
    (crate / "src" / "uxtheme").mkdir(parents=True)
    bare = crate / "src" / "uxtheme" / "draw.rs"
    bare.write_text("use ntdll_sys::nt::*;\n\npub fn f() {}\n")
    done = crate / "src" / "uxtheme" / "main.rs"
    done.write_text("use crate::prelude::*;\n\npub fn g() {}\n")
    state = {"stem": "uxtheme", "tus": ["dll/win32/uxtheme/draw.c", "dll/win32/uxtheme/main.c"]}
    monkeypatch.setattr(port, "_crate_dir", lambda state: crate)
    monkeypatch.setattr(port, "load_state", lambda stem: state)
    ran: list[str] = []
    monkeypatch.setattr(port, "stage_integrate", ran.append)
    assert port._unintegrated_modules(state) == [bare]
    port._ensure_integrated("uxtheme")
    assert ran == ["uxtheme"]
    bare.write_text("use crate::prelude::*;\n\npub fn f() {}\n")
    port._ensure_integrated("uxtheme")
    assert ran == ["uxtheme"]


def test_scaffold_rederives_switch_facts_when_it_changes_the_sys_crate(tmp_path, monkeypatch):
    """jscript: derive measured case labels against the --replace-crate predecessor's
    com-sys, seeded no facts, and scaffold then wrote an ntdll-sys crate -- translate's audit
    refused dispex.c and jscript.c on 34 SWITCH_CONST_IN_BASE_HEADER errors."""
    from types import SimpleNamespace as NS

    import rustconv.port as port

    state = {
        "stem": "jscript",
        "crate": "jscript-rust",
        "module_dir": "dll/win32/jscript",
        "tus": [],
        "usermode": True,
        "switch_facts": [],
        "switch_enums": ["VT_BOOL"],
        "stages": [],
    }
    crate = tmp_path / "jscript-rust"
    (crate / "src").mkdir(parents=True)
    sys_seq = iter(["com-sys", "ntdll-sys"])
    fresh = NS(
        findings=[NS(code="SWITCH_CONST_ENUM_PREFIXED", detail="`SCRIPTSTATE_STARTED` (x)")],
        module=NS(is_usermode=True, crate_stem="jscript"),
    )
    monkeypatch.setattr(port, "load_state", lambda stem: state)
    monkeypatch.setattr(port, "_crate_dir", lambda st: crate)
    monkeypatch.setattr(port, "derive", lambda *a, **k: fresh)
    monkeypatch.setattr(port.pd, "resolve_sys_crate", lambda *a: next(sys_seq))
    monkeypatch.setattr(port.pd, "scaffold_crate", lambda *a, **k: [])
    monkeypatch.setattr(port, "_switch_facts_all_arches", lambda *a: ["VT_BOOL"])
    monkeypatch.setattr(port, "add_workspace_member", lambda c: False)
    monkeypatch.setattr(port, "_seed_switch_facts", lambda st, p: None)
    monkeypatch.setattr(port, "_record", lambda *a, **k: None)
    port.stage_scaffold(tmp_path, None)
    assert state["switch_facts"] == ["VT_BOOL"]
    assert state["switch_enums"] == ["SCRIPTSTATE_STARTED"]
