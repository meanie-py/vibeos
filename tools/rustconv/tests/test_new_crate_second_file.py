"""A new module's crate dir holds only rustconv's assembled src after file 1, no Cargo.toml.

winmm, winhttp and uxtheme each bought their first file and then refused every later one
with "no Cargo.toml -- cannot derive the FFI substrate". The dir is still a NEW module's, so
it resolves as the first file did.
"""

from __future__ import annotations

from rustconv.projects.reactos import targets


def test_cargo_toml_less_dir_is_a_new_module(tmp_path, monkeypatch):
    monkeypatch.setattr(targets, "RUST_DIR", tmp_path)
    (tmp_path / "newmod-rust" / "src" / "newmod").mkdir(parents=True)
    crate, exists = targets._resolve_output_crate("newmod")
    assert crate == tmp_path / "newmod-rust"
    assert exists is False
    assert targets._resolve_sys_name(crate, exists, None) == "ntdll-sys"


def test_scaffolded_crate_reads_its_declared_substrate(tmp_path, monkeypatch):
    monkeypatch.setattr(targets, "RUST_DIR", tmp_path)
    (tmp_path / "newmod-rust").mkdir()
    (tmp_path / "newmod-rust" / "Cargo.toml").write_text(
        '[dependencies]\ncom-sys = { path = "x" }\n'
    )
    crate, exists = targets._resolve_output_crate("newmod")
    assert exists is True
    assert targets._resolve_sys_name(crate, exists, None) == "com-sys"
