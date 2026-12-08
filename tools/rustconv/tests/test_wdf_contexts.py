"""wdf_contexts: a KMDF driver's WDF_DECLARE_CONTEXT_TYPE declarations -> kmdf-sys macros."""

from rustconv import wdf_contexts as wc


def test_declarations_in_both_forms_skip_comments_and_wrapper_defines(tmp_path):
    h = tmp_path / "hostctl.h"
    h.write_text(
        "WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(UcxController, UcxGetControllerContext);\n"
        "// WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(Old, OldGet);\n"
        "#define DECLARE_CTX(t) \\\n    WDF_DECLARE_CONTEXT_TYPE(t)\n"
        "WDF_DECLARE_CONTEXT_TYPE( DEVICE_CONTEXT );\n"
        "WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(UcxController, UcxGetControllerContext);\n"
    )
    assert wc.declarations([h]) == [
        ("UcxController", "UcxGetControllerContext"),
        ("DEVICE_CONTEXT", "WdfObjectGet_DEVICE_CONTEXT"),
    ]


def _crate(tmp_path, kmdf=True):
    (tmp_path / "src" / "ucx").mkdir(parents=True)
    (tmp_path / "Cargo.toml").write_text(
        "[dependencies]\n" + ('kmdf-sys = { path = "../kmdf-sys" }\n' if kmdf else "")
    )
    (tmp_path / "src" / "lib.rs").write_text("pub mod prelude;\npub mod ucx {\n    pub mod a;\n}\n")
    (tmp_path / "src" / "prelude.rs").write_text("pub use kmdf_sys::*;\n")
    return tmp_path


def test_wire_writes_declares_and_reexports_once(tmp_path):
    crate = _crate(tmp_path)
    assert wc.is_kmdf_crate(crate) and not wc.is_kmdf_crate(_crate(tmp_path / "w", kmdf=False))
    decls = [("UcxController", "UcxGetControllerContext")]
    assert wc.wire(crate, "ucx", decls)
    body = (crate / "src" / "ucx" / "wdf_contexts.rs").read_text()
    assert (
        "kmdf_sys::WDF_DECLARE_CONTEXT_TYPE_WITH_NAME!(UcxController, UcxGetControllerContext);"
        in body
    )
    lib = (crate / "src" / "lib.rs").read_text()
    assert lib.count("pub mod wdf_contexts;") == 1 and lib.index("wdf_contexts") > lib.index(
        "pub mod ucx {"
    )
    assert (crate / "src" / "prelude.rs").read_text().count(
        "pub use crate::ucx::wdf_contexts::*;"
    ) == 1
    assert not wc.wire(crate, "ucx", decls)  # idempotent
    assert not wc.wire(crate, "ucx", [])


def test_a_glob_reexport_counts_its_crates_macros(tmp_path):
    from rustconv import crate_integrate as ci

    ws = tmp_path
    (ws / "kmdf-sys" / "src").mkdir(parents=True)
    (ws / "kmdf-sys" / "src" / "contexts.rs").write_text(
        "#[macro_export]\nmacro_rules! WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE { () => {} }\n"
    )
    crate = ws / "drv-rust"
    (crate / "src").mkdir(parents=True)
    (crate / "src" / "prelude.rs").write_text("pub use kmdf_sys::*;\npub use crate::types::*;\n")
    assert "WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE" in ci.prelude_macros(crate)


def test_a_translated_type_info_copy_is_dropped_with_its_attributes():
    from rustconv.wdf_contexts import drop_translated_type_infos

    text = (
        "use crate::prelude::*;\n"
        "// _WDF_UcxRootHub_TYPE_INFO: WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(UcxRootHub, G)\n"
        "#[no_mangle]\n"
        "pub static mut _WDF_UcxRootHub_TYPE_INFO: WDF_OBJECT_CONTEXT_TYPE_INFO = X {\n"
        "    Size: 1,\n"
        "    UniqueType: core::ptr::null_mut(),\n"
        "};\n"
        "#[no_mangle]\n"
        "pub static mut _WDF_Other_TYPE_INFO: WDF_OBJECT_CONTEXT_TYPE_INFO = Y;\n"
        "pub fn keep() {}\n"
    )
    assert drop_translated_type_infos(text, {"UcxRootHub"}) == (
        "use crate::prelude::*;\n"
        "#[no_mangle]\n"
        "pub static mut _WDF_Other_TYPE_INFO: WDF_OBJECT_CONTEXT_TYPE_INFO = Y;\n"
        "pub fn keep() {}\n"
    )
