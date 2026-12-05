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


def test_resolve_lands_pre_prelude_modules_on_the_prelude(tmp_path, monkeypatch):
    """uxtheme's modules were bought before the crate had a prelude, so translate's
    integrate never ran: each kept `use ntdll_sys::nt::*;` and could not see the island
    (~5000 errors). resolve integrates them first; an already-integrated module is left."""
    from rustconv import port

    crate = tmp_path / "uxtheme-rust"
    (crate / "src" / "uxtheme").mkdir(parents=True)
    (crate / "src" / "prelude.rs").write_text("pub use crate::types::*;\n")
    bare = crate / "src" / "uxtheme" / "draw.rs"
    bare.write_text("use ntdll_sys::nt::*;\nuse core::ffi::c_void;\n\npub fn f() {}\n")
    done = crate / "src" / "uxtheme" / "main.rs"
    done_text = "use crate::prelude::*;\n\npub fn g() {}\n"
    done.write_text(done_text)
    monkeypatch.setattr(port, "_crate_dir", lambda state: crate)
    state = {"stem": "uxtheme", "tus": ["dll/win32/uxtheme/draw.c", "dll/win32/uxtheme/main.c"]}
    landed = port._integrate_pre_prelude_modules(state)
    assert landed == [bare]
    assert "use crate::prelude::*;" in bare.read_text()
    assert "ntdll_sys::nt::*" not in bare.read_text()
    assert done.read_text() == done_text
