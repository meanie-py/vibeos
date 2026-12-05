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
