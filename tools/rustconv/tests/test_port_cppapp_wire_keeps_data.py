"""`port cppapp`'s lib.rs rewrite drops the .cpp units' module lines, but never a `port data`
module that happens to share its TU's name (portcls's guid.cpp -> `guid`): losing it took all
51 GUIDs out of the build while cargo stayed green, and the cell link failed on every one."""

from rustconv import port


def test_wire_keeps_the_port_data_module(tmp_path, monkeypatch):
    crate = tmp_path / "m-rust"
    (crate / "src" / "m").mkdir(parents=True)
    (crate / "src" / "lib.rs").write_text(
        "pub mod prelude;\n"
        "pub mod m {\n"
        "    pub mod adapter;\n"
        "    pub mod guid; // C data: `port data`\n"
        "}\n"
    )
    (crate / "src" / "prelude.rs").write_text("pub use crate::types::*;\n")
    (crate / "src" / "m" / "cpp_classes.rs").write_text("pub struct C;\n")
    monkeypatch.setattr(port, "_crate_dir", lambda state: crate)
    state = {"crate": "m-rust", "stem": "m", "cpp_tus": ["adapter.cpp", "guid.cpp"], "tus": []}
    port._cppapp_wire_crate(state)
    lib = (crate / "src" / "lib.rs").read_text()
    assert "pub mod guid; // C data: `port data`" in lib
    assert "pub mod adapter;" not in lib
    assert "pub mod cpp_classes;" in lib
