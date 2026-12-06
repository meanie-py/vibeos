"""port derive: a flipped module's C, in the OBJECT library its cargo link depends on."""

from pathlib import Path

from rustconv.port import _cargo_body_stem


def test_an_extra_depends_object_library_takes_the_body_crates_stem(tmp_path: Path):
    (tmp_path / "CMakeLists.txt").write_text(
        "add_library(portcls_shims OBJECT a.cpp)\n"
        "add_cargo_module(portcls portcls-cargo portcls.sys\n"
        "    KIND kernelmodedriver\n    BODY_CRATE portcls-rust\n"
        "    DESTINATION reactos/system32/drivers\n"
        "    EXTRA_DEPENDS portcls_shims psdk asm)\n"
    )
    assert _cargo_body_stem(tmp_path, "portcls_shims") == "portcls"
    assert _cargo_body_stem(tmp_path, "psdkx") is None
    assert _cargo_body_stem(tmp_path, "portcls") is None
