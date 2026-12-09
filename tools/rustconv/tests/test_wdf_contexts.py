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


def test_references_to_a_dropped_type_info_reach_kmdf_sys_one_identity():
    # usbhub3: registration named the translated static, the getter kmdf-sys's -- two
    # addresses, and WDF identifies a context type by address, so lookups returned NULL.
    from rustconv.wdf_contexts import retarget_type_info_refs

    types = {"HubReportWork", "HubUsb4TargetContext", "HubFdo"}
    reg = (
        "WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(addr_of_mut!(A),"
        " core::ptr::addr_of!(_WDF_HubReportWork_TYPE_INFO));"
    )
    assert retarget_type_info_refs(reg, types) == (
        "WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(addr_of_mut!(A), HubReportWork);"
    )
    reg2 = (
        "WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(\n    addr_of_mut!(A),\n"
        "    &_WDF_HubUsb4TargetContext_TYPE_INFO,\n);"
    )
    assert "    HubUsb4TargetContext,\n" in retarget_type_info_refs(reg2, types)
    other = "let u = _WDF_HubFdo_TYPE_INFO.UniqueType; let p = &_WDF_HubFdo_TYPE_INFO;"
    assert retarget_type_info_refs(other, types) == (
        "let u = (*WDF_GET_CONTEXT_TYPE_INFO!(HubFdo)).UniqueType;"
        " let p = WDF_GET_CONTEXT_TYPE_INFO!(HubFdo);"
    )
    # A type the module does not own is left alone.
    assert retarget_type_info_refs("&_WDF_Other_TYPE_INFO", types) == "&_WDF_Other_TYPE_INFO"
