"""prelude_resolve.defined_outside_siblings: a sibling import never shadows the prelude."""

from rustconv import prelude_resolve as pr


def test_a_name_the_prelude_defines_is_reported_and_the_import_block_is_not(tmp_path):
    prelude = tmp_path / "prelude.rs"
    prelude.write_text(
        "pub unsafe fn E1000ReadUlong(a: u32) {}\n"
        + pr.render_siblings({"E1000ReadUlong": "nic_h", "MiniportISR": "interrupt"}, "e1000")
    )
    names = pr.defined_outside_siblings(prelude)
    assert "E1000ReadUlong" in names
    assert "MiniportISR" not in names


def test_a_named_reexport_counts_but_a_glob_and_the_import_block_do_not(tmp_path):
    # devmgr: cppapp's block re-exports HARDWARE_PAGE_DATA by name; a sibling import of it
    # as well was E0252.
    prelude = tmp_path / "prelude.rs"
    prelude.write_text(
        "pub use crate::devmgr::cpp_classes::*;\n"
        "pub use crate::devmgr::cpp_classes::{CNode, HARDWARE_PAGE_DATA};\n"
        "pub use win32macros_rust::LOWORD;\n"
        + pr.render_siblings({"HARDWARE_PAGE_DATA": "cpp_classes", "IsDeviceHidden": "misc"}, "m")
    )
    names = pr.defined_outside_siblings(prelude)
    assert {"CNode", "HARDWARE_PAGE_DATA", "LOWORD"} <= names
    assert "IsDeviceHidden" not in names
    assert "*" not in names
