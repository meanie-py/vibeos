"""resolve replaces an island's opaque stub with the TU's whole struct -- both bindgen
spellings of "no fields known" (d3d10's d3d10_effect_prop_dependency, 2026-12-06)."""

import re

from rustconv.crate_integrate import OPAQUE_STUB_FIELD as _OPAQUE_STUB_FIELD

_STUB = rf"^pub struct (\w+) \{{\n{_OPAQUE_STUB_FIELD}\n\}}"


def test_both_bindgen_stub_spellings_are_opaque():
    incomplete = "pub struct _CFFILE {\n    _unused: [u8; 0],\n}\n"
    empty = (
        "#[repr(C)]\n#[derive(Debug, Copy, Clone)]\n"
        "pub struct d3d10_effect_prop_dependency {\n    pub _address: u8,\n}\n"
    )
    assert re.findall(_STUB, incomplete, re.M) == ["_CFFILE"]
    assert re.findall(_STUB, empty, re.M) == ["d3d10_effect_prop_dependency"]


def test_a_struct_with_a_real_field_is_not_a_stub():
    assert not re.findall(
        _STUB, "pub struct S {\n    pub _address: u8,\n    pub x: u32,\n}\n", re.M
    )
    assert not re.findall(_STUB, "pub struct S {\n    pub address: u8,\n}\n", re.M)


def test_integrate_keeps_a_whole_definition_of_an_island_stub(tmp_path):
    from rustconv.crate_integrate import integrate

    crate = tmp_path / "x-rust"
    (crate / "src" / "x").mkdir(parents=True)
    (crate / "src" / "prelude.rs").write_text("pub use crate::types::*;\n")
    (crate / "src" / "types.rs").write_text(
        '#[cfg(target_arch = "x86_64")] #[path = "types_amd64.rs"] mod types_arch;\n'
        "pub use types_arch::*;\n"
    )
    (crate / "src" / "types_amd64.rs").write_text(
        "#[repr(C)]\npub struct dep {\n    pub _address: u8,\n}\n"
        "#[repr(C)]\npub struct island_real {\n    pub a: u32,\n}\n"
    )
    src = (
        "#[repr(C)]\npub struct dep {\n    pub id: u32,\n}\n"
        "#[repr(C)]\npub struct island_real {\n    pub a: u32,\n}\n"
    )
    out = integrate(src, crate, module="x")[0]
    assert "pub struct dep {\n    pub id: u32," in out
    assert "pub struct island_real" not in out


def test_a_keyword_module_path_is_raw(tmp_path):
    from rustconv.crate_integrate import _module_path

    src = tmp_path / "src"
    (src / "d3d11").mkdir(parents=True)
    (src / "d3d11" / "async.rs").write_text("")
    assert _module_path(src / "d3d11" / "async.rs", src) == "crate::d3d11::r#async"


def test_a_stub_resolve_already_replaced_by_an_import_is_still_not_provided():
    from rustconv.crate_integrate import island_deferred

    text = (
        "use crate::d3d10::effect::dep; // whole in the TU that defines it (port resolve)\n"
        "use crate::prelude::other;\n"
    )
    assert island_deferred(text) == {"dep"}


def test_an_old_keyword_import_is_made_raw():
    from rustconv.crate_integrate import raw_keyword_use_paths

    code = "use crate::prelude::*;\nuse crate::d3d11::async::d3d_query_create;\n"
    assert raw_keyword_use_paths(code) == (
        "use crate::prelude::*;\nuse crate::d3d11::r#async::d3d_query_create;\n"
    )
