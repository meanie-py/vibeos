"""ks.h's C++ DEFINE_GUIDSTRUCT is a selectany `__uuid__X` in every C++ TU; bindgen reads the
header as C (`extern GUID X`). Ported, nothing defines plain `X` -- portcls had 11 undefined."""

from rustconv import c_data_port as cdp


def test_prelude_alias_means_the_aliased_symbol(tmp_path):
    src = tmp_path / "src"
    (src / "m").mkdir(parents=True)
    (src / "prelude.rs").write_text(
        "pub use crate::types::__uuid__KSPROPSETID_Synth as KSPROPSETID_Synth; // sdk alias\n"
    )
    (src / "m" / "a.rs").write_text("fn f() { g(&KSPROPSETID_Synth, &KSPROPSETID_Pin); }\n")
    refs = cdp._crate_references(src)
    assert "__uuid__KSPROPSETID_Synth" in refs
    assert "KSPROPSETID_Synth" not in refs
    assert "KSPROPSETID_Pin" in refs
