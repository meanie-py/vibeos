"""A cargo cell's DELAY imports are import libraries the module links.

cryptui's cell has `.delay_import_lib("dll/win32/wintrust/wintrust.spec", ...)`, and resolve
refused WinVerifyTrust & co. as "no import library this module links exports it".
"""

from __future__ import annotations

from pathlib import Path

from rustconv.prelude_resolve import _cargo_cell_specs


def test_cell_delay_import_specs_are_read(tmp_path: Path) -> None:
    for rel in ("dll/win32/wintrust/wintrust.spec", "dll/win32/ole32/ole32.spec"):
        (tmp_path / rel).parent.mkdir(parents=True)
        (tmp_path / rel).write_text("@ stdcall X()\n")
    cell = tmp_path / "sdk/lib/rust/m-cargo"
    cell.mkdir(parents=True)
    (cell / "build.rs").write_text(
        "Linker::new(t)\n"
        '    .delay_import_lib("dll/win32/wintrust/wintrust.spec", "wintrust.dll", "wintrust")\n'
        '    .import_lib("dll/win32/ole32/ole32.spec", "ole32.dll", "ole32")\n'
    )
    specs = _cargo_cell_specs("add_cargo_module(m m-cargo m.dll KIND win32dll)", tmp_path)
    assert specs is not None
    assert {p.name for p in specs} == {"wintrust.spec", "ole32.spec"}
